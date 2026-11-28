//! ftng command-line entry point.
//!
//! Bootstrap scope: command surface and version/help only. File operations
//! arrive in later OpenSpec changes.

use std::process::ExitCode;

use anyhow::{Result, bail};
use clap::{Parser, Subcommand};

/// Keep media files in order.
#[derive(Debug, Parser)]
#[command(name = "ftng", version, about, long_about = None)]
struct Cli {
    /// Turn on debug logging.
    #[arg(long, global = true)]
    debug: bool,

    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// List phtools/ftng-friendly media files.
    Ls,
    /// Rename files to the ftng standard name.
    Rename,
    /// Move files to a target folder.
    Move,
    /// Copy files to a backup folder.
    Backup,
    /// Set DateTimeOriginal/CreateDate from the name.
    Fixdto,
    /// Set FileModifyDate from the name.
    Fixfmd,
    /// Print tags stored in a file.
    Gettags,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    if cli.debug {
        env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("debug")).init();
    } else {
        env_logger::init();
    }

    match run(cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("ftng: {err}");
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> Result<()> {
    let Some(command) = cli.command else {
        bail!("no command selected; run `ftng --help`");
    };
    match command {
        Command::Ls
        | Command::Rename
        | Command::Move
        | Command::Backup
        | Command::Fixdto
        | Command::Fixfmd
        | Command::Gettags => bail!("command is not implemented yet"),
    }
}
