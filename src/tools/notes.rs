use super::{Tool, parse};
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{fs, io::Read, path::PathBuf};

pub struct Notes(pub PathBuf);

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Input {
    keyword: String,
}

#[derive(Serialize)]
struct Hit {
    file: String,
    line: usize,
    excerpt: String,
}

impl Tool for Notes {
    fn name(&self) -> &'static str {
        "search_notes"
    }
    fn description(&self) -> &'static str {
        "Find case-insensitive literal keyword or phrase matches in local Markdown notes. Returns up to five file, line, and excerpt records."
    }
    fn parameters(&self) -> Value {
        json!({"type":"object","additionalProperties":false,"required":["keyword"],"properties":{
            "keyword":{"type":"string","minLength":1,"maxLength":100}
        }})
    }
    fn execute(&self, raw: &str) -> Result<Value> {
        let input: Input = parse(raw)?;
        let keyword = input.keyword.trim().to_lowercase();
        ensure!(
            (1..=100).contains(&keyword.chars().count()),
            "Keyword must contain 1 to 100 characters"
        );
        let mut entries = fs::read_dir(&self.0)
            .context("Cannot open notes directory")?
            .collect::<std::io::Result<Vec<_>>>()?;
        entries.sort_by_key(|entry| entry.file_name());
        let mut hits = Vec::new();
        for entry in entries {
            if !entry.file_type()?.is_file()
                || entry.path().extension().and_then(|ext| ext.to_str()) != Some("md")
            {
                continue;
            }
            let mut content = String::new();
            fs::File::open(entry.path())?
                .take(262_145)
                .read_to_string(&mut content)?;
            ensure!(
                content.len() <= 262_144,
                "Split large notes into Markdown files of at most 256 KiB"
            );
            for (index, line) in content.lines().enumerate() {
                if line.to_lowercase().contains(&keyword) {
                    hits.push(Hit {
                        file: entry.file_name().to_string_lossy().into_owned(),
                        line: index + 1,
                        excerpt: line.trim().chars().take(400).collect(),
                    });
                    if hits.len() == 5 {
                        return Ok(serde_json::to_value(hits)?);
                    }
                }
            }
        }
        Ok(serde_json::to_value(hits)?)
    }
}
