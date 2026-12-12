# Asynchronous Rust

- Tokio schedules asynchronous work on a runtime.
- An async function creates a future. Use .await to obtain its result.
- When using blocking file operations from an asynchronous runtime, move the work to a blocking worker.
