# Reusable project prompt for Codex

Build a beginner-friendly Rust terminal project named Rust_Study_Agent. Use Rust 2024 and Cargo. Use the existing files as a reference if they are available. Keep the application name Rust_Study_Agent in the banner and use rust_study_agent as the Cargo package and crate identifier.

Use DeepSeek's official Chat Completions API at https://api.deepseek.com/chat/completions. Check the official documentation for the supported model and request schema. Default to deepseek-flash, disable thinking, and support DEEPSEEK_MODEL in .env. Read DEEPSEEK_API_KEY locally with dotenvy. Use reqwest with rustls and a timeout. Never log or commit the key. Supply an empty .env.example.

Create src/main.rs for the terminal loop and /help, /reset, /exit. Put DeepSeek request and response types in src/model.rs, orchestration in src/agent.rs, and a registry in src/tools/mod.rs. Read the editable system prompt from prompts/system.txt at compile time.

Implement three typed Rust functions callable through the model's tool interface. Search top-level Markdown notes by case-insensitive keyword and return snippets with filenames and line numbers. Add, list, and complete study tasks, validating dates and priorities and storing changes in data/tasks.json with atomic writes. Calculate weighted GPA as sum(credits × grade points) / sum(credits), validating course inputs. Use the tool call ID to link results to the corresponding assistant message. Limit tool rounds and handle provider and tool errors clearly. Keep conversation history in memory and saved tasks on disk.

Include sample notes, representative chat inputs, a mocked offline test for the multi-step conversation, and step-by-step Mac setup instructions. Include a Cargo.lock. Run cargo fmt --check, cargo test --locked, and cargo clippy --locked --all-targets -- -D warnings. Report exactly what passed and whether a real API call was verified. Explain each file, each dependency, the tool loop, and how to reproduce the demo with a user's own credential.
