mod gpa;
mod notes;
mod tasks;

use anyhow::{Context, Result, bail};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use std::{collections::BTreeMap, path::Path};

pub trait Tool: Send + Sync {
    fn name(&self) -> &'static str;
    fn description(&self) -> &'static str;
    fn parameters(&self) -> Value;
    fn execute(&self, raw: &str) -> Result<Value>;
}

fn parse<T: DeserializeOwned>(raw: &str) -> Result<T> {
    serde_json::from_str(raw).context("Invalid tool arguments")
}

pub struct Registry(BTreeMap<&'static str, Box<dyn Tool>>);

impl Registry {
    pub fn study(notes: &Path, tasks: &Path) -> Self {
        let tools: Vec<Box<dyn Tool>> = vec![
            Box::new(notes::Notes(notes.into())),
            Box::new(tasks::Tasks(tasks.into())),
            Box::new(gpa::Gpa),
        ];
        Self(tools.into_iter().map(|tool| (tool.name(), tool)).collect())
    }

    pub fn declarations(&self) -> Vec<Value> {
        self.0.values().map(|tool| json!({"type":"function","function":{
            "name":tool.name(),"description":tool.description(),"parameters":tool.parameters()
        }})).collect()
    }

    pub fn execute(&self, name: &str, raw: &str) -> Result<Value> {
        if raw.len() > 16_384 {
            bail!("Tool arguments exceed 16 KiB");
        }
        self.0
            .get(name)
            .with_context(|| format!("Unknown tool: {name}"))?
            .execute(raw)
    }
}
