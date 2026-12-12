# Development documentation

## Overview and scope

University students often keep study notes and deadlines in different places. This assistant lets students look up a topic, use what they found to create a review task, and check a GPA using the same conversation. The command-line interface fits the course's Rust scope and keeps the agent behavior visible during a defense.

| Tool | Input | Output |
| --- | --- | --- |
| `search_notes` | Keyword or phrase | Up to five matching excerpts with file names and line numbers |
| `manage_tasks` | Add with title, date and priority, list with an optional completed filter, or complete by ID | Structured task results with IDs and completion state |
| `calculate_gpa` | One to thirty courses with names, credits, and letter grades | Grade points per course, total credits, and weighted GPA |

Search is literal and case-insensitive. It only reads top-level Markdown files from the configured notes directory. The GPA scale uses A and A+ = 4.0, A− = 3.7, B+ = 3.3, B = 3.0, B− = 2.7, C+ = 2.3, C = 2.0, C− = 1.7, D+ = 1.3, D = 1.0, D− = 0.7, and F = 0.0. GPA is the sum of credits × points divided by total credits, rounded to two decimal places. A university's official scale can differ. The project excludes calendar sync, notifications, and document embeddings to keep the runtime and tool behavior inspectable.

## Architecture

```mermaid
flowchart TD
    CLI["CLI"] --> Agent["ReAct loop and conversation"]
    Agent <-->|"Messages and tool requests"| DeepSeek["DeepSeek HTTP API"]
    Agent <-->|"Calls and observations"| Registry["Tool registry"]
    Registry --> Files["Markdown notes and task JSON"]
```

```mermaid
sequenceDiagram
    participant Student
    participant Agent
    participant DeepSeek
    participant Tool
    Student->>Agent: Study request
    loop Up to six rounds
        Agent->>DeepSeek: Full conversation and declarations
        DeepSeek-->>Agent: Assistant message
        alt Tool calls present
            Agent->>Tool: Execute typed arguments
            Tool-->>Agent: Success or error observation
        else Final answer
            Agent-->>Student: Reply and stop
        end
    end
```

`Agent::turn` receives one request, appends a user message and asks the model for the next assistant message. With tool calls, it records the complete assistant message first, then pairs each result to the original call ID. With a text-only response, it returns that answer. The next request starts with the existing history. At six rounds the CLI returns the observations collected so far.

`Tool` exposes metadata and one execution entry point. The registry builds declarations and dispatches by name. Each tool deserializes its own Rust input type using Serde, validates its domain and serializes a typed output. Unknown tools, malformed JSON and local file errors become observations with `ok: false`. The model can react using the same conversation. A failed inference is retried once with a diagnostic system observation. If the API fails again, the turn ends with a readable status and any collected results.

Tokio runs the CLI and asynchronous HTTP client. Tool implementations run on Tokio blocking workers, preserving responsiveness of the asynchronous runtime during local I/O. The agent awaits each dispatch before the next one, so task calls in one model batch have defined order. Every HTTP request has a 30-second timeout.

## API contract

The client makes a bearer-authenticated JSON POST to `https://api.deepseek.com/chat/completions`. It uses `deepseek-flash` by default. The request contains `model`, `messages`, `tools`, `tool_choice: "auto"`, `enable_thinking: false`, and `stream: false`. Each declaration uses `type: "function"` and a function object with `name`, `description`, and a JSON Schema `parameters` object.

The client deserializes `choices[0].message`. Tool requests carry an ID, function name and a JSON-encoded argument string. Tool response messages have role `tool`, the original `tool_call_id`, and serialized JSON content. A malformed envelope or an invalid assistant message takes the same bounded retry path as a network error.

[DeepSeek Chat Completions API](https://api-docs.deepseek.com/api/create-chat-completion/)

## State and guardrails

- **Conversation memory** lives in a vector of protocol messages and supports follow-up commands until exit or `/reset`. The CLI stops accepting new turns once the message count reaches its limit.
- **Persistent task memory** lives in `data/tasks.json` by default and survives restart. Each record stores an ID, title, ISO date, priority and completion status. A separate lock file serializes load/modify/save operations across cooperating local instances. A same-directory temporary file is synced before atomic replacement. An invalid store returns an observation and remains available for repair.
- **Input limits** include user message length, tool argument size, note size, task count and model rounds. The registry exposes a fixed tool list and the notes tool accepts a search term rather than a file path. The prompt treats note contents as untrusted data. The trace flag prints tool observations and retry diagnostics.
- **Chained tasks** can use a source excerpt to form a task title, save it, and then complete and list that same item in a later turn. The model chooses the order from the instructions and observations.

## Dependencies

| Crate | Purpose |
| --- | --- |
| Tokio | Async runtime and blocking tool workers |
| Reqwest with Rustls | HTTPS calls with a per-request timeout |
| Serde and Serde JSON | Typed tool inputs and outputs, protocol, and storage |
| Anyhow | Context-rich application errors |
| Chrono | Calendar-date validation and serialization |
| Dotenvy | Load local configuration without shell execution |
| Tempfile | Race-safe temporary files for atomic task updates and isolated tests |

## Verification and limitations

The offline integration tests cover the note-to-task chain, rejection and correction of a malformed date, a simulated timeout followed by a successful retry, conversation continuity, completion persistence, weighted GPA, the six-round cap, unknown tools and preservation of a corrupt store. See `demo/offline-transcript.txt` for the captured execution of the multi-turn test. The scripted test model deliberately supplies those calls. The course presentation requires the real online model, which can choose a different path. Follow the live run instructions in the README to capture that evidence.

The application uses one local device and a JSON file, with a fixed task limit. Searching large note collections would benefit from indexing. A configurable grading policy and a deliberate confirmation step for sensitive task modifications are sensible extensions.

## Oral defense guide

1. Open `src/agent.rs` and explain where the model chooses a tool versus finishing the response.
2. Follow one call ID through the assistant request and tool observation.
3. Open the task tool. Explain how a date fails deserialization, how the error reaches the model, and why the retry can safely use a corrected date.
4. Explain why the lock is separate from the data file, and how a restart restores tasks.
5. Demonstrate online behavior with the three prompts. Save the live terminal capture for the course. The brief specifies the archive naming format `Name-StudentID-RustProject` for your own submission and requires a private repository if you share a repository URL.
