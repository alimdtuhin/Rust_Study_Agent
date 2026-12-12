use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{env, time::Duration};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Message {
    pub role: String,
    pub content: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tool_calls: Vec<Call>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_call_id: Option<String>,
}

impl Message {
    pub fn text(role: &str, text: impl Into<String>) -> Self {
        Self {
            role: role.into(),
            content: Some(text.into()),
            tool_calls: vec![],
            tool_call_id: None,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Call {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub function: Function,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Function {
    pub name: String,
    pub arguments: String,
}

pub trait Model {
    fn complete(
        &self,
        history: &[Message],
        tools: &[Value],
    ) -> impl std::future::Future<Output = Result<Message>>;
}

pub struct DeepSeek {
    client: reqwest::Client,
    endpoint: reqwest::Url,
    key: String,
    model: String,
}

#[derive(Deserialize)]
struct Response {
    choices: Vec<Choice>,
}

#[derive(Deserialize)]
struct Choice {
    message: Message,
}

impl DeepSeek {
    pub fn from_env() -> Result<Self> {
        let key = env::var("DEEPSEEK_API_KEY").context("Set DEEPSEEK_API_KEY in .env")?;
        ensure!(!key.trim().is_empty(), "Set DEEPSEEK_API_KEY in .env");
        let endpoint = reqwest::Url::parse("https://api.deepseek.com/chat/completions")?;
        Ok(Self {
            client: reqwest::Client::builder()
                .timeout(Duration::from_secs(30))
                .redirect(reqwest::redirect::Policy::none())
                .build()?,
            endpoint,
            key: key.trim().to_owned(),
            model: env::var("DEEPSEEK_MODEL").unwrap_or_else(|_| "deepseek-flash".into()),
        })
    }
}

impl Model for DeepSeek {
    async fn complete(&self, history: &[Message], tools: &[Value]) -> Result<Message> {
        let response = self
            .client
            .post(self.endpoint.clone())
            .bearer_auth(&self.key)
            .json(
                &json!({"model": self.model, "messages": history, "tools": tools,
                "tool_choice": "auto", "max_tokens": 2048, "thinking": {"type": "disabled"}, "stream": false}),
            )
            .send()
            .await
            .context("DeepSeek request failed or timed out")?
            .error_for_status()
            .context("DeepSeek returned an HTTP error")?;
        let body: Response = response
            .json()
            .await
            .context("DeepSeek returned an invalid response")?;
        body.choices
            .into_iter()
            .next()
            .map(|choice| choice.message)
            .context("DeepSeek returned no choices")
    }
}
