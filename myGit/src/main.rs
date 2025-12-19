// src/main.rs
//
// Minimal CLI entrypoint
// Responsibilities:
// 1) Define CLI shape
// 2) Parse Args
// 3) Dispatch to command handlers
// 4) Print errors, set exit code


mod commands;
mod core;

use clap::{Parser,Subcommand};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(name = "mygit", version, about = "A minimal Git-like VCS written in Rust")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand, Debug)]
enum Command {
    /// Initialize new repository in the given directory (or current directory)
    Init {
         /// Target directory to initialize (defaults to current)
         #[arg(value_name = "PATH")]
         path: Option<PathBuf>,
    }

    // TODO Add more commands
}
// TODO Define CLI interface

// TODO Parse command-line arguments

// TODO Dispatch to per-command modules
fn run() -> anyhow::Result<()> {

    let cli = Cli::parse();

    match cli.command{
        Command::Init { path } => commands::init::run(path)
    }

}

fn main() {

    if let Err(error) = run() {
        eprintln!("error: {error}");
        std::process::exit(1);
    }
    

}