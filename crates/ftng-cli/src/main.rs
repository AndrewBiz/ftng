//! ftng command-line entry point.

use std::io::{BufWriter, ErrorKind, Write};
use std::path::PathBuf;
use std::process::ExitCode;

use anyhow::{Context, Result, bail};
use clap::{Args, Parser, Subcommand};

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
    Ls(LsArgs),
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

#[derive(Debug, Args, Default)]
struct LsArgs {
    /// Directories and/or file masks. Empty means `.` and `*.*`.
    #[arg(value_name = "DIR_OR_FILEMASK")]
    paths: Vec<PathBuf>,

    /// Recurse into subdirectories.
    #[arg(short = 'R', long)]
    recursive: bool,

    /// Only include filenames whose clean ending is in START..END.
    #[arg(short = 'r', long)]
    range: Option<String>,

    /// Print supported file extensions and exit.
    #[arg(long)]
    supported_types: bool,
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
        Command::Ls(args) => run_ls(args),
        Command::Rename
        | Command::Move
        | Command::Backup
        | Command::Fixdto
        | Command::Fixfmd
        | Command::Gettags => bail!("command is not implemented yet"),
    }
}

fn run_ls(args: LsArgs) -> Result<()> {
    if args.supported_types {
        for extension in ftng_core::contract::media_type::supported_extensions() {
            println!("{extension}");
        }
        return Ok(());
    }

    let request = ftng_core::ops::ls::LsRequest {
        paths: args.paths,
        recursive: args.recursive,
        range: args.range,
    };
    let files = ftng_core::ops::ls::list(&request).map_err(anyhow::Error::msg)?;

    let stdout = std::io::stdout();
    let mut output = BufWriter::new(stdout.lock());
    for path in files {
        if let Err(err) = writeln!(output, "{}", path.display()) {
            if err.kind() == ErrorKind::BrokenPipe {
                return Ok(());
            }
            return Err(err).context("writing ls output");
        }
    }
    if let Err(err) = output.flush() {
        if err.kind() == ErrorKind::BrokenPipe {
            return Ok(());
        }
        return Err(err).context("flushing ls output");
    }
    Ok(())
}
