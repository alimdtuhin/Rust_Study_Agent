# Rust_Study_Agent

Rust_Study_Agent is a terminal study assistant. Ask it to search your Rust notes, save revision tasks, or calculate a credit-weighted GPA. DeepSeek decides when a tool is needed. Rust runs that tool and returns the result to the model so it can answer you. The app runs on a MacBook Air without a GPU. The model runs through DeepSeek's paid API.

## 1. Open the project on your Mac

Download the ZIP. If your browser already expanded it, open the extracted folder. If the ZIP is still in Downloads and there is no existing `Rust_Study_Agent` folder there, run:

```bash
cd ~/Downloads
unzip Rust_Study_Agent.zip
cd Rust_Study_Agent
pwd
ls
```

If Finder expanded the ZIP already, run only `cd ~/Downloads/Rust_Study_Agent` and the two checks. You should see `Cargo.toml`, `Cargo.lock`, and the `src` folder. You can also open the folder in VS Code using **File → Open Folder**, then select **Terminal → New Terminal**. Both the VS Code terminal and the macOS Terminal app can run the following commands.

## 2. Check Rust

```bash
rustc --version
cargo --version
```

If you already have Rust 1.89 or later, continue to step 3. If Rust is missing, install it from [rustup](https://rustup.rs/), then reopen the terminal. If you previously installed Rust with rustup and need to update or add the check tools, run:

```bash
rustup update stable
rustup component add rustfmt clippy
```

Cargo downloads the libraries listed in `Cargo.toml` on the first build. The `--locked` flag uses the dependency versions recorded in `Cargo.lock`.

## 3. Add your DeepSeek API key

1. Sign in at the [DeepSeek API Platform](https://platform.deepseek.com/api_keys) and create an API key. Check your account balance before running the live demo. See the [official models and pricing](https://api-docs.deepseek.com/quick_start/pricing/) for usage rates.
2. Run the commands below in the folder containing `Cargo.toml`. The `-n` flag preserves an existing `.env`.

```bash
cp -n .env.example .env
chmod 600 .env
nano .env
```

3. Replace the first line with your actual key after the equals sign. Leave the model set to `deepseek-flash`.

```dotenv
DEEPSEEK_API_KEY=PASTE_YOUR_REAL_KEY_HERE
DEEPSEEK_MODEL=deepseek-flash
```

4. In nano, press **Ctrl+O**, **Enter**, then **Ctrl+X**. Keep the real key private. Git ignores `.env`, and the template in the ZIP contains an empty key. An existing shell variable takes precedence over `.env`. If your terminal has an old key or model set, run `unset DEEPSEEK_API_KEY DEEPSEEK_MODEL` before launching to use the settings from the file.

## 4. Verify and run

```bash
cargo fmt --check
cargo build --locked
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
cargo run --locked -- --help
cargo run --locked -- --trace
```

The tests use a simulated model and work without an API key. After the last command, the terminal prints `Rust_Study_Agent | /help for commands` and waits at `You>`. Type the following lines one at a time at that prompt. Wait for each reply before sending the next line.

```text
Search my Rust notes for ownership.
Add a high-priority task called Review borrowing, due 2027-01-20.
List my pending tasks.
Complete the task you just created. Then list all tasks.
Calculate my weighted GPA for Rust (3 credits, A) and Mathematics (2 credits, B).
/exit
```

The notes answer should cite a line in `rust-revision.md`. The saved task should have an ID. You can stop the app, run it again, and ask it to list all tasks to check persistence. The expected GPA is `(3 × 4.0 + 2 × 3.0) / 5 = 3.60` on the project's scale. Use `/reset` to clear conversation history. Saved tasks remain available across sessions.

`--trace` shows local tool results and model retry messages. Run `cargo run --locked` for the same app with less terminal output. Conversation content and tool results included in a request are sent to DeepSeek. Use sample notes and example tasks for your first demo.

## 5. Run the scripted demo

The first demo prompt asks DeepSeek to try an impossible date, observe the Rust validation error, and correct it before saving the task. The next prompt completes the task, and the last calculates the GPA. The agent chooses when to call tools, so its wording and exact tool sequence can vary.

```bash
demo_dir="$(mktemp -d)"
cargo run --locked -- --trace --tasks-file "$demo_dir/tasks.json" \
  < prompts/demo.txt 2>&1 | tee "$demo_dir/live-demo.txt"
```

This uses a separate task file. Check the output for a note hit, a rejected date if the model attempted it, a successful add and completion, and GPA 3.60. For the deterministic version of the validation and retry demo, run:

```bash
cargo test --locked multi_turn_with_tool_and_network_recovery -- --nocapture
```

## Files and folders

| Path | Job |
| --- | --- |
| `Cargo.toml` | Declares the `rust_study_agent` package, Rust edition, and libraries. |
| `Cargo.lock` | Records the resolved dependency versions. Cargo generates and maintains it. |
| `.env.example` | Safe template for local settings. |
| `.env` | You create this file locally for your API key. |
| `.gitignore` | Keeps the key, task data, build outputs, and macOS metadata out of Git. |
| `src/lib.rs` | Exposes the agent, model client, and tools to the CLI and integration tests. |
| `src/main.rs` | Starts the app, reads `.env`, parses flags, and handles terminal commands. |
| `src/model.rs` | Builds the HTTPS request and parses assistant messages and tool calls. |
| `src/agent.rs` | Stores conversation history and runs the model → tools → model loop. |
| `src/tools/mod.rs` | Describes allowed tools to DeepSeek and dispatches calls by name. |
| `src/tools/notes.rs` | Finds matching lines in Markdown notes and returns excerpts with citations. |
| `src/tools/tasks.rs` | Validates task inputs and loads or updates the local JSON task store. |
| `src/tools/gpa.rs` | Maps letter grades to points and calculates a credit-weighted GPA. |
| `notes/` | Contains two sample Markdown files. Add your own top-level `.md` notes here. |
| `data/tasks.json` | Created on the first successful task write. Stores task IDs, due dates, priorities and completion status. |
| `prompts/system.txt` | Runtime instructions sent to DeepSeek. Cargo embeds this file when the app is built. |
| `prompts/demo.txt` | Example inputs for the running agent. |
| `prompts/build-with-codex.md` | Copyable prompt for building or extending the project with Codex. |
| `tests/agent_flow.rs` | Simulates model replies and checks tool execution, recovery, and stored data. |
| `demo/offline-transcript.txt` | Example transcript from the simulated conversation. |
| `docs/DESIGN.md` | Architecture, implementation details, and oral-defense walkthrough. |
| `target/` | Build outputs created by Cargo. |

## How to build it from an empty folder

Use this route if you want to assemble the project file by file for practice. The ZIP contains every source file, prompt, and sample. Create the practice project under a different parent from the extracted ZIP if they share the same name.

```bash
mkdir -p ~/Documents/rust-agent-practice
cd ~/Documents/rust-agent-practice
cargo new Rust_Study_Agent --name rust_study_agent
cd Rust_Study_Agent
mkdir -p src/tools prompts notes tests docs demo
```

1. Replace the generated `Cargo.toml` and `src/main.rs` with the supplied versions. Copy the supplied `Cargo.lock`, `.gitignore`, and `.env.example` into the same folder. You can view or paste these files in VS Code. If you intentionally choose to resolve fresh dependencies, run `cargo generate-lockfile` to create a new lockfile.
2. Add `src/lib.rs` and the four files under `src/tools/`. Start by reading the notes and GPA functions. Then read the tasks file to see how task validation and persistence work.
3. Add `src/model.rs`, `src/agent.rs`, and all files from `prompts/`. The app needs `prompts/system.txt` when it compiles.
4. Copy `notes/`, `tests/`, `docs/`, and `demo/` from the supplied project. Run `cargo check --locked` to check the source.
5. Follow steps 3 and 4 above to add your key, run the tests, and start the app.

## How one request moves through the app

When you type “Search my Rust notes for ownership,” `main.rs` passes your text to `Agent::turn`. The agent sends the conversation and tool definitions through `model.rs`. DeepSeek can reply with a call such as `search_notes` with an ownership keyword. Rust validates the arguments, searches local Markdown files, and sends the matching lines back to DeepSeek using the original tool call ID. DeepSeek uses those lines to compose the answer you see at the terminal. A task request follows the same loop but writes to the local task file. A GPA request follows the loop and returns a number calculated in Rust.

The app allows up to six model rounds per turn. A failed model request is retried once. Conversation history stays in memory while the process is open, which is how “complete the task you just added” can refer to a previous result. To change the agent's instructions, edit `prompts/system.txt` and run `cargo run --locked` again.

## Troubleshooting

| What you see | What to check |
| --- | --- |
| Cargo cannot find `Cargo.toml` | Run `pwd` and `ls`, then change to the project folder. |
| `Set DEEPSEEK_API_KEY in .env` | Check the file with `ls -a`. Confirm the variable is named `DEEPSEEK_API_KEY` and has a value. |
| HTTP 401 | Check that the key is active and was created on the DeepSeek API platform. Check for a stale shell variable. |
| HTTP 402 | Check the API account balance. |
| HTTP 429 | Wait briefly and retry after the rate limit eases. |
| Invalid model or request | Check `DEEPSEEK_MODEL=deepseek-flash` and compare with the current API docs. |
| Timed out or could not connect | Check that your network can reach `api.deepseek.com`. |
| No local note matches | Launch from the project directory and check that the note is a top-level Markdown file containing the term. |

See the [DeepSeek API quickstart](https://api-docs.deepseek.com/), [Chat Completions reference](https://api-docs.deepseek.com/api/create-chat-completion/), and [API error codes](https://api-docs.deepseek.com/quick_start/error_codes/).

If you use this for your course, follow your brief's requirement to write and explain your own submitted implementation. The design walkthrough and reference code give you a working project to study and adapt.
