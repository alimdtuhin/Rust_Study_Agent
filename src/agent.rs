use crate::{
    model::{Message, Model},
    tools::Registry,
};
use anyhow::{Result, ensure};
use serde_json::json;
use std::{collections::HashSet, sync::Arc};

const MAX_ROUNDS: usize = 6;
const SYSTEM: &str = include_str!("../prompts/system.txt");

pub struct Agent<M> {
    model: M,
    tools: Arc<Registry>,
    history: Vec<Message>,
    trace: bool,
}

impl<M: Model> Agent<M> {
    pub fn new(model: M, tools: Registry, trace: bool) -> Self {
        Self {
            model,
            tools: Arc::new(tools),
            history: vec![Message::text("system", SYSTEM)],
            trace,
        }
    }

    pub fn reset(&mut self) {
        self.history.truncate(1);
    }

    pub async fn turn(&mut self, input: &str) -> Result<String> {
        let input = input.trim();
        ensure!(
            (1..=4_000).contains(&input.chars().count()),
            "Enter 1 to 4000 characters"
        );
        ensure!(
            self.history.len() < 120,
            "Session history is full. Use /reset to start a fresh conversation"
        );
        self.history.push(Message::text("user", input));
        let declarations = self.tools.declarations();
        let mut observations = Vec::new();

        for _ in 0..MAX_ROUNDS {
            let assistant = match self.complete(&declarations).await {
                Ok(message) => message,
                Err(error) => {
                    return Ok(self.finish(
                        format!("Model unavailable after retry: {error:#}"),
                        &observations,
                    ));
                }
            };
            let calls = assistant.tool_calls.clone();
            if calls.is_empty() {
                let answer = assistant.content.clone().unwrap_or_default();
                self.history.push(assistant);
                return Ok(answer);
            }
            // The provider requires the assistant request before its linked tool responses.
            self.history.push(assistant);
            for call in calls {
                let tools = Arc::clone(&self.tools);
                let name = call.function.name;
                let worker_name = name.clone();
                let raw = call.function.arguments;
                // Sequential dispatch preserves the ordering of task mutations within a batch.
                let result =
                    tokio::task::spawn_blocking(move || tools.execute(&worker_name, &raw)).await;
                let observation = match result {
                    Ok(Ok(value)) => json!({"ok":true,"result":value}),
                    Ok(Err(error)) => json!({"ok":false,"error":format!("{error:#}")}),
                    Err(_) => json!({"ok":false,"error":"Tool worker stopped unexpectedly"}),
                };
                if self.trace {
                    eprintln!("[tool] {name} -> {observation}");
                }
                observations.push(format!("{name} -> {observation}"));
                let mut message = Message::text("tool", observation.to_string());
                message.tool_call_id = Some(call.id);
                self.history.push(message);
            }
        }
        Ok(self.finish(
            format!("Stopped after {MAX_ROUNDS} model rounds."),
            &observations,
        ))
    }

    async fn complete(&mut self, declarations: &[serde_json::Value]) -> Result<Message> {
        let message = self
            .model
            .complete(&self.history, declarations)
            .await
            .and_then(validate);
        match message {
            Ok(message) => Ok(message),
            Err(error) => {
                // A request failure has no tool call ID. Send its observation as a system diagnostic.
                let mut request = self.history.clone();
                request[0] = Message::text(
                    "system",
                    format!(
                        "{SYSTEM}\nRuntime observation: the preceding inference request failed: {error:#}. Continue from the supplied conversation; any tool observations already recorded remain valid."
                    ),
                );
                if self.trace {
                    eprintln!("[model] {error:#}. Retrying once.");
                }
                self.model
                    .complete(&request, declarations)
                    .await
                    .and_then(validate)
            }
        }
    }

    fn finish(&mut self, mut answer: String, observations: &[String]) -> String {
        if !observations.is_empty() {
            answer.push_str("\nTool observations so far:\n");
            answer.push_str(&observations.join("\n"));
        }
        self.history.push(Message::text("assistant", &answer));
        answer
    }
}

fn validate(message: Message) -> Result<Message> {
    ensure!(message.role == "assistant", "Unexpected model message role");
    ensure!(
        message.tool_calls.len() <= 8,
        "Model returned more than eight simultaneous tool calls"
    );
    let mut ids = HashSet::new();
    for call in &message.tool_calls {
        ensure!(
            call.kind == "function" && !call.id.is_empty() && ids.insert(call.id.as_str()),
            "Model returned a malformed tool call"
        );
    }
    ensure!(
        !message.tool_calls.is_empty()
            || message
                .content
                .as_ref()
                .is_some_and(|text| !text.trim().is_empty()),
        "Model returned an empty reply"
    );
    Ok(message)
}
