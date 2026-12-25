//! The `weavejig` command-line interface.

mod commands;

use std::path::PathBuf;
use std::process::ExitCode;

use anyhow::{Context, Result};
use clap::{CommandFactory, Parser, Subcommand};
use weavejig::config;

use commands::check::CheckArgs;
use commands::format::FormatArgs;
use commands::migrate::MigrateArgs;
use commands::rules::RulesArgs;
use commands::{EXIT_ERROR, EXIT_OK};

/// Syntax trees are made of many small allocations, which this allocator is
/// much faster at than those of most systems.
#[global_allocator]
static ALLOCATOR: mimalloc::MiMalloc = mimalloc::MiMalloc;

/// Parsing and formatting recurse through nested code, so worker threads get
/// more stack than the default.
const STACK_SIZE: usize = 32 * 1024 * 1024;

#[derive(Parser)]
#[command(
    name = "weavejig",
    version,
    about = "A fast linter and formatter for Java"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,

    /// Use this configuration file instead of searching for `weavejig.toml`
    #[arg(long, global = true, value_name = "FILE")]
    config: Option<PathBuf>,
}

#[derive(Subcommand)]
enum Command {
    /// Lint Java files
    Check(CheckArgs),
    /// Format Java files
    Format(FormatArgs),
    /// List the lint rules, or describe some of them
    Rules(RulesArgs),
    /// Convert a Checkstyle configuration or a PMD ruleset to `weavejig.toml`
    Migrate(MigrateArgs),
    /// Run as a language server, for editors, on standard input and output
    Server,
    /// Print a script that completes `weavejig` commands in a shell
    Completions { shell: clap_complete::Shell },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    commands::catch_panics();
    // Run on a thread with a large stack; see `STACK_SIZE`.
    let worker = std::thread::Builder::new()
        .stack_size(STACK_SIZE)
        .spawn(move || run(cli));
    let result = match worker.map(|handle| handle.join()) {
        Ok(Ok(result)) => result,
        Ok(Err(_)) => Err(anyhow::anyhow!(
            "weavejig crashed; this is a bug, please report it"
        )),
        Err(error) => Err(error.into()),
    };
    match result {
        Ok(code) => ExitCode::from(code),
        Err(error) => {
            eprintln!("error: {error:#}");
            ExitCode::from(EXIT_ERROR)
        }
    }
}

fn run(cli: Cli) -> Result<u8> {
    rayon::ThreadPoolBuilder::new()
        .stack_size(STACK_SIZE)
        .build_global()
        .ok();
    let cwd = std::env::current_dir().context("cannot determine the current directory")?;
    // The configuration is the one above the current directory, or above the
    // file that standard input stands for.
    let load = |stdin: Option<&PathBuf>| {
        let start = match stdin.and_then(|file| file.parent()) {
            Some(parent) => cwd.join(parent),
            None => cwd.clone(),
        };
        config::load(cli.config.as_deref(), &start)
    };
    match cli.command {
        Command::Check(args) => {
            let loaded = load(args.stdin_filename.as_ref())?;
            commands::check::run(args, &loaded)
        }
        Command::Format(args) => {
            let loaded = load(args.stdin_filename.as_ref())?;
            commands::format::run(args, &loaded)
        }
        Command::Rules(args) => commands::rules::run(args),
        Command::Migrate(args) => commands::migrate::run(args),
        Command::Server => commands::server::run(cli.config),
        Command::Completions { shell } => {
            let mut script = Vec::new();
            clap_complete::generate(shell, &mut Cli::command(), "weavejig", &mut script);
            commands::print(&String::from_utf8(script)?)?;
            Ok(EXIT_OK)
        }
    }
}
