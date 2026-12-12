use super::{Tool, parse};
use anyhow::{Context, Result, ensure};
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    fs,
    io::{ErrorKind, Write},
    path::PathBuf,
};

pub struct Tasks(pub PathBuf);

#[derive(Clone, Copy, Debug, Serialize, Deserialize, Ord, PartialOrd, Eq, PartialEq)]
#[serde(rename_all = "snake_case")]
enum Priority {
    High,
    Medium,
    Low,
}

#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
enum Input {
    Add {
        title: String,
        due: NaiveDate,
        priority: Priority,
    },
    List {
        include_completed: Option<bool>,
    },
    Complete {
        id: u64,
    },
}

#[derive(Serialize, Deserialize)]
struct Task {
    id: u64,
    title: String,
    due: NaiveDate,
    priority: Priority,
    completed: bool,
}

#[derive(Serialize)]
#[serde(tag = "action", rename_all = "snake_case")]
enum Output<'a> {
    Added { task: &'a Task },
    Listed { tasks: Vec<&'a Task> },
    Completed { task: &'a Task },
}

impl Tool for Tasks {
    fn name(&self) -> &'static str {
        "manage_tasks"
    }
    fn description(&self) -> &'static str {
        "Manage saved study tasks. add needs title, due (YYYY-MM-DD) and priority (high, medium, low); list optionally takes include_completed; complete needs an existing numeric id. List first if the ID is unknown."
    }
    fn parameters(&self) -> Value {
        json!({"type":"object","additionalProperties":false,"required":["action"],"properties":{
            "action":{"type":"string","enum":["add","list","complete"]},
            "title":{"type":"string"},"due":{"type":"string","description":"YYYY-MM-DD"},
            "priority":{"type":"string","enum":["high","medium","low"]},"id":{"type":"integer","minimum":1},
            "include_completed":{"type":"boolean"}
        }})
    }
    fn execute(&self, raw: &str) -> Result<Value> {
        let input: Input = parse(raw)?;
        // Keep the lock on a separate file because save() replaces the data file.
        let mut lock_path = self.0.as_os_str().to_os_string();
        lock_path.push(".lock");
        if let Some(parent) = self.0.parent().filter(|path| !path.as_os_str().is_empty()) {
            fs::create_dir_all(parent)?;
        }
        let lock = fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(false)
            .open(lock_path)?;
        lock.lock().context("Cannot lock the task store")?;
        let mut tasks = self.load()?;
        let output = match input {
            Input::Add {
                title,
                due,
                priority,
            } => {
                let title = title.trim();
                ensure!(
                    (1..=200).contains(&title.chars().count()),
                    "Task title must contain 1 to 200 characters"
                );
                ensure!(
                    tasks.len() < 500,
                    "The task store is limited to 500 entries"
                );
                if let Some(existing) = tasks.iter().find(|task| {
                    !task.completed
                        && task.title == title
                        && task.due == due
                        && task.priority == priority
                }) {
                    return Ok(json!({"action":"already_exists","task":existing}));
                }
                let id = tasks
                    .iter()
                    .map(|task| task.id)
                    .max()
                    .unwrap_or(0)
                    .checked_add(1)
                    .context("Task ID limit reached")?;
                tasks.push(Task {
                    id,
                    title: title.into(),
                    due,
                    priority,
                    completed: false,
                });
                self.save(&tasks)?;
                Output::Added {
                    task: tasks.last().context("New task was missing")?,
                }
            }
            Input::List { include_completed } => {
                let mut visible: Vec<_> = tasks
                    .iter()
                    .filter(|task| include_completed.unwrap_or(false) || !task.completed)
                    .collect();
                visible.sort_by_key(|task| (task.completed, task.due, task.priority, task.id));
                Output::Listed { tasks: visible }
            }
            Input::Complete { id } => {
                let index = tasks
                    .iter()
                    .position(|task| task.id == id)
                    .with_context(|| {
                        format!("Task {id} not found. List tasks to find a valid ID.")
                    })?;
                tasks[index].completed = true;
                self.save(&tasks)?;
                Output::Completed {
                    task: &tasks[index],
                }
            }
        };
        Ok(serde_json::to_value(output)?)
    }
}

impl Tasks {
    fn load(&self) -> Result<Vec<Task>> {
        match fs::read(&self.0) {
            Ok(bytes) => serde_json::from_slice(&bytes)
                .context("Task store is damaged; preserve it and repair the JSON"),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(Vec::new()),
            Err(error) => Err(error).context("Cannot read the task store"),
        }
    }

    fn save(&self, tasks: &[Task]) -> Result<()> {
        let directory = self
            .0
            .parent()
            .filter(|path| !path.as_os_str().is_empty())
            .unwrap_or_else(|| std::path::Path::new("."));
        fs::create_dir_all(directory)?;
        // Write in the same directory so replacement is atomic on the local filesystem.
        let mut pending = tempfile::NamedTempFile::new_in(directory)?;
        serde_json::to_writer_pretty(&mut pending, tasks)?;
        pending.write_all(b"\n")?;
        pending.as_file().sync_all()?;
        pending
            .persist(&self.0)
            .context("Cannot replace the task store")?;
        Ok(())
    }
}
