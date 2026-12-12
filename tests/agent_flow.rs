use anyhow::{Result, bail};
use rust_study_agent::{
    agent::Agent,
    model::{Call, Function, Message, Model},
    tools::Registry,
};
use serde_json::Value;
use std::{cell::Cell, path::Path};

struct Script(Cell<usize>);

fn call(id: &str, name: &str, arguments: &str) -> Message {
    let mut message = Message::text("assistant", "");
    message.content = None;
    message.tool_calls.push(Call {
        id: id.into(),
        kind: "function".into(),
        function: Function {
            name: name.into(),
            arguments: arguments.into(),
        },
    });
    message
}

impl Model for Script {
    async fn complete(&self, history: &[Message], _: &[Value]) -> Result<Message> {
        let step = self.0.get();
        self.0.set(step + 1);
        let last = history.last().unwrap().content.as_deref().unwrap();
        Ok(match step {
            0 => call("notes", "search_notes", r#"{"keyword":"ownership"}"#),
            1 => {
                assert_eq!(
                    history.last().unwrap().tool_call_id.as_deref(),
                    Some("notes")
                );
                assert!(last.contains("rust-revision.md"));
                call(
                    "bad",
                    "manage_tasks",
                    r#"{"action":"add","title":"Review ownership","due":"tomorrow","priority":"high"}"#,
                )
            }
            2 => {
                assert!(last.contains("\"ok\":false"));
                call(
                    "retry",
                    "manage_tasks",
                    r#"{"action":"add","title":"Review ownership","due":"2027-01-20","priority":"high"}"#,
                )
            }
            3 => {
                assert!(last.contains("\"id\":1"));
                Message::text("assistant", "Found the ownership note and saved task #1.")
            }
            4 => bail!("simulated API timeout"),
            5 => {
                assert!(
                    history[0]
                        .content
                        .as_deref()
                        .unwrap()
                        .contains("simulated API timeout")
                );
                assert!(history.iter().any(|message| message.content.as_deref()
                    == Some("Found the ownership note and saved task #1.")));
                call("done", "manage_tasks", r#"{"action":"complete","id":1}"#)
            }
            6 => {
                assert!(last.contains("\"completed\":true"));
                Message::text("assistant", "Task #1 completed.")
            }
            7 => call(
                "gpa",
                "calculate_gpa",
                r#"{"courses":[{"name":"Rust","credits":3,"grade":"A"},{"name":"Math","credits":2,"grade":"B"}]}"#,
            ),
            8 => {
                assert!(last.contains("\"weighted_gpa\":3.6"));
                Message::text("assistant", "Your weighted GPA is 3.60.")
            }
            _ => panic!("unexpected model call"),
        })
    }
}

#[tokio::test]
async fn multi_turn_with_tool_and_network_recovery() -> Result<()> {
    let directory = tempfile::tempdir()?;
    let tasks = directory.path().join("tasks.json");
    let mut agent = Agent::new(
        Script(Cell::new(0)),
        Registry::study(Path::new("notes"), &tasks),
        true,
    );
    for (request, expected) in [
        (
            "Find my ownership notes and create a review task for 2027-01-20.",
            "saved task #1",
        ),
        ("Complete that task.", "Task #1 completed"),
        (
            "Calculate my GPA for Rust (3 credits, A) and Math (2 credits, B).",
            "3.60",
        ),
    ] {
        println!("You> {request}");
        let answer = agent.turn(request).await?;
        println!("Agent> {answer}");
        assert!(answer.contains(expected));
    }
    let reopened = Registry::study(Path::new("notes"), &tasks);
    let listed = reopened.execute(
        "manage_tasks",
        r#"{"action":"list","include_completed":true}"#,
    )?;
    assert_eq!(listed["tasks"][0]["completed"], true);
    Ok(())
}

struct Repeats(Cell<usize>);

impl Model for Repeats {
    async fn complete(&self, _: &[Message], _: &[Value]) -> Result<Message> {
        let calls = self.0.get();
        self.0.set(calls + 1);
        Ok(call(&format!("loop-{calls}"), "nonexistent", "{}"))
    }
}

#[tokio::test]
async fn iteration_limit_preserves_observations() -> Result<()> {
    let directory = tempfile::tempdir()?;
    let mut agent = Agent::new(
        Repeats(Cell::new(0)),
        Registry::study(Path::new("notes"), &directory.path().join("tasks.json")),
        false,
    );
    let result = agent.turn("Test the loop limit.").await?;
    assert!(result.contains("Stopped after 6 model rounds"));
    assert_eq!(result.matches("Unknown tool").count(), 6);
    Ok(())
}

#[test]
fn corrupt_task_store_is_preserved() -> Result<()> {
    let directory = tempfile::tempdir()?;
    let tasks = directory.path().join("tasks.json");
    std::fs::write(&tasks, "invalid json")?;
    let registry = Registry::study(Path::new("notes"), &tasks);
    let result = registry.execute(
        "manage_tasks",
        r#"{"action":"add","title":"Test","due":"2027-01-20","priority":"high"}"#,
    );
    assert!(result.is_err());
    assert_eq!(std::fs::read_to_string(tasks)?, "invalid json");
    Ok(())
}
