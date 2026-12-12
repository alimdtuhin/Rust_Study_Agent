use anyhow::{Context, Result, bail};
use rust_study_agent::{agent::Agent, model::DeepSeek, tools::Registry};
use std::{
    io::{self, Write},
    path::{Path, PathBuf},
};

#[tokio::main]
async fn main() -> Result<()> {
    let mut trace = false;
    let mut tasks = PathBuf::from("data/tasks.json");
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" => {
                println!(
                    "Usage: Rust_Study_Agent [--trace] [--tasks-file PATH]\nRun from the project directory. Commands: /help, /reset, /exit"
                );
                return Ok(());
            }
            "--trace" => trace = true,
            "--tasks-file" => tasks = args.next().context("--tasks-file needs a path")?.into(),
            _ => bail!("Unknown argument {arg}. Use --help."),
        }
    }
    if let Err(error) = dotenvy::dotenv()
        && !error.not_found()
    {
        bail!("Could not load .env. Check its syntax.");
    }
    let mut agent = Agent::new(
        DeepSeek::from_env()?,
        Registry::study(Path::new("notes"), &tasks),
        trace,
    );
    let mut input = String::new();
    println!("Rust_Study_Agent | /help for commands");
    loop {
        print!("You> ");
        io::stdout().flush()?;
        input.clear();
        if io::stdin().read_line(&mut input)? == 0 {
            break;
        }
        match input.trim() {
            "" => continue,
            "/exit" => break,
            "/help" => println!(
                "Ask about notes, calculate a GPA or manage tasks. /reset clears this conversation. /exit quits."
            ),
            "/reset" => {
                agent.reset();
                println!("Conversation cleared.");
            }
            request => match agent.turn(request).await {
                Ok(answer) => println!("Agent> {answer}"),
                Err(error) => eprintln!("Input error: {error:#}"),
            },
        }
    }
    Ok(())
}
