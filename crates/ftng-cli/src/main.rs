//! ftng command-line entry point.

use std::ffi::{OsStr, OsString};
use std::io::{BufRead, BufWriter, ErrorKind, IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use anyhow::{Context, Result, bail};
use chrono::{Duration, NaiveDateTime};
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
    Rename(RenameArgs),
    /// Move files to a target folder.
    Move(MoveArgs),
    /// Copy files to a backup folder.
    Backup(BackupArgs),
    /// Set DateTimeOriginal/CreateDate from the name.
    Fixdto(FixdtoArgs),
    /// Set FileModifyDate from the name.
    Fixfmd(FixfmdArgs),
    /// Print tags stored in a file.
    Gettags(GettagsArgs),
}

impl Command {
    /// Canonical subcommand name used in diagnostics.
    fn name(&self) -> &'static str {
        match self {
            Self::Ls(_) => "ls",
            Self::Rename(_) => "rename",
            Self::Move(_) => "move",
            Self::Backup(_) => "backup",
            Self::Fixdto(_) => "fixdto",
            Self::Fixfmd(_) => "fixfmd",
            Self::Gettags(_) => "gettags",
        }
    }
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

#[derive(Debug, Args, Default)]
struct RenameArgs {
    /// Files to rename. If empty, paths are read from stdin.
    #[arg(value_name = "FILE")]
    files: Vec<PathBuf>,

    /// Author nickname (3–6 ASCII letters).
    #[arg(short = 'a', long)]
    author: Option<String>,

    /// Force one metadata tag as date source.
    #[arg(short = 't', long)]
    tag: Option<String>,

    /// Clean standard names back to original names.
    #[arg(short = 'c', long)]
    clean: bool,

    /// Rename back to the original name (ftools ftstd --undo compatibility).
    #[arg(long, conflicts_with_all = ["author", "clean", "tag", "shift_time", "manual_date", "header"])]
    undo: bool,

    /// Shift the date in a standard name by SECONDS.
    #[arg(short = 's', long)]
    shift_time: Option<i64>,

    /// Manual date-time for non-standard names (YYYYmmdd-HHMMSS).
    #[arg(short = 'm', long)]
    manual_date: Option<String>,

    /// Header to strip (clean) or prepend (manual).
    #[arg(short = 'H', long)]
    header: Option<String>,

    /// Print planned renames without touching the filesystem.
    #[arg(long)]
    dry_run: bool,

    /// Allow replacing an existing target.
    #[arg(long)]
    force: bool,
}

#[derive(Debug, Args, Default)]
struct MoveArgs {
    /// Target folder. Defaults to the current directory.
    #[arg(short = 't', long, value_name = "TARGET_FOLDER")]
    target: Option<PathBuf>,

    /// Files to move. If empty, paths are read from stdin.
    #[arg(value_name = "FILE")]
    files: Vec<PathBuf>,

    /// Put raw images in RAW/ and video in VIDEO/.
    #[arg(short = 'a', long)]
    arrange: bool,

    /// Print planned moves without touching the filesystem.
    #[arg(long)]
    dry_run: bool,

    /// Allow replacing an existing target.
    #[arg(long)]
    force: bool,
}

#[derive(Debug, Args, Default)]
struct GettagsArgs {
    /// Files to inspect. If empty, paths are read from stdin.
    #[arg(value_name = "FILE")]
    files: Vec<PathBuf>,

    /// Print all tags instead of the phtools selection.
    #[arg(long = "full_dump", alias = "full-dump")]
    full_dump: bool,
}

#[derive(Debug, Args, Default)]
struct FixfmdArgs {
    /// Files to process. If empty, paths are read from stdin.
    #[arg(value_name = "FILE")]
    files: Vec<PathBuf>,

    /// Plan only; do not change mtime.
    #[arg(short = 'N', long = "no-run", alias = "dry-run")]
    no_run: bool,
}

#[derive(Debug, Args, Default)]
struct FixdtoArgs {
    /// Files to process. If empty, paths are read from stdin.
    #[arg(value_name = "FILE")]
    files: Vec<PathBuf>,

    /// Plan only; do not write metadata.
    #[arg(short = 'N', long = "no-run", alias = "dry-run")]
    no_run: bool,
}

#[derive(Debug, Args, Default)]
struct BackupArgs {
    /// Backup folder. Defaults to ./backup.
    #[arg(short = 'b', long, default_value = "backup")]
    backup: PathBuf,

    /// Files to back up. If empty, paths are read from stdin.
    #[arg(value_name = "FILE")]
    files: Vec<PathBuf>,

    /// Print planned copies without touching the filesystem.
    #[arg(long)]
    dry_run: bool,

    /// Allow replacing an existing backup file.
    #[arg(long)]
    force: bool,
}

const ALIASES: &[(&str, &str)] = &[
    ("ftls", "ls"),
    ("ftstd", "rename"),
    ("phls", "ls"),
    ("phrename", "rename"),
    ("phmove", "move"),
    ("phbackup", "backup"),
    ("phfixdto", "fixdto"),
    ("phfixfmd", "fixfmd"),
    ("phgettags", "gettags"),
];

fn main() -> ExitCode {
    let (argv, alias) = normalize_argv(std::env::args_os().collect());
    if alias.is_some() && argv.iter().skip(1).any(is_version_flag) {
        println!("ftng {}", env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }
    let cli = Cli::parse_from(argv);
    let command_name = cli.command.as_ref().map(Command::name);
    if cli.debug {
        env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("debug")).init();
    } else {
        env_logger::init();
    }

    match run(cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            match command_name {
                Some(command) => eprintln!("ftng {command}: {err}"),
                None => eprintln!("ftng: {err}"),
            }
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
        Command::Rename(args) => run_rename(args),
        Command::Move(args) => run_move(args),
        Command::Backup(args) => run_backup(args),
        Command::Fixdto(args) => run_fixdto(args),
        Command::Fixfmd(args) => run_fixfmd(args),
        Command::Gettags(args) => run_gettags(args),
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

fn run_rename(args: RenameArgs) -> Result<()> {
    const COMMAND: &str = "rename";
    let author = match args.author.as_deref() {
        Some(author) => {
            ftng_core::contract::author::normalize_author(author)
                .map_err(|err| anyhow::anyhow!("{err}"))?;
            Some(author.to_string())
        }
        None => None,
    };

    let manual_datetime =
        match args.manual_date.as_deref() {
            Some(raw) => Some(NaiveDateTime::parse_from_str(raw, "%Y%m%d-%H%M%S").map_err(
                |_| anyhow::anyhow!("invalid --manual-date {raw:?}; expected YYYYmmdd-HHMMSS"),
            )?),
            None => None,
        };

    let clean_mode = args.clean || args.undo;
    if clean_mode {
        if author.is_some() || manual_datetime.is_some() || args.tag.is_some() {
            bail!("--clean/--undo cannot be combined with -a, -t or -m");
        }
        if args.shift_time.is_some() {
            bail!("--clean/--undo cannot be combined with -s");
        }
    } else if manual_datetime.is_some() {
        if author.is_none() {
            bail!("--manual-date requires -a");
        }
        if args.tag.is_some() {
            bail!("--manual-date cannot be combined with -t");
        }
    } else if args.shift_time.is_some() {
        if author.is_some() || args.tag.is_some() || args.header.is_some() {
            bail!("--shift-time cannot be combined with -a, -t or -H");
        }
        if args.shift_time == Some(0) {
            bail!("--shift-time must not be zero");
        }
    } else if author.is_some() {
        if args.header.is_some() {
            bail!("--header requires --clean or --manual-date");
        }
    } else {
        bail!("needs -a, --clean, --shift-time or --manual-date");
    }

    let base_mode = if clean_mode {
        ftng_core::ops::rename::RenameMode::Clean {
            header: args.header.clone(),
        }
    } else if let Some(datetime) = manual_datetime {
        ftng_core::ops::rename::RenameMode::Manual {
            datetime,
            author: author.clone().expect("validated above"),
            header: args.header.clone(),
        }
    } else if let Some(seconds) = args.shift_time {
        ftng_core::ops::rename::RenameMode::ShiftTime { seconds }
    } else {
        ftng_core::ops::rename::RenameMode::Standard {
            author: author.clone().expect("validated above"),
            tag: args.tag.clone(),
        }
    };
    let manual_step = if matches!(base_mode, ftng_core::ops::rename::RenameMode::Manual { .. }) {
        args.shift_time.unwrap_or(0)
    } else {
        0
    };
    let mut manual_current = match &base_mode {
        ftng_core::ops::rename::RenameMode::Manual { datetime, .. } => Some(*datetime),
        _ => None,
    };

    let inputs = read_paths(args.files, "rename")?;

    let stdout = std::io::stdout();
    let mut output = BufWriter::new(stdout.lock());
    let mut errors = 0usize;
    for path in inputs {
        let mut increment_manual = false;
        let mode = match (&base_mode, manual_current) {
            (ftng_core::ops::rename::RenameMode::Manual { author, header, .. }, Some(datetime)) => {
                ftng_core::ops::rename::RenameMode::Manual {
                    datetime,
                    author: author.clone(),
                    header: header.clone(),
                }
            }
            (other, _) => other.clone(),
        };
        match ftng_core::ops::rename::rename_with_mode(&path, &mode, args.dry_run, args.force) {
            Ok(outcome) => {
                increment_manual = !outcome.kept_name_date;
                if outcome.changed {
                    if let Some(tag) = outcome.date_source.as_deref() {
                        match tag {
                            "manual" => eprintln!(
                                "ftng {COMMAND}: '{}' using manual date for date-time-in-the-name",
                                path.display()
                            ),
                            "shift-time" => eprintln!(
                                "ftng {COMMAND}: '{}' shifted date-time from the standard name",
                                path.display()
                            ),
                            _ => eprintln!(
                                "ftng {COMMAND}: '{}' using tag '{tag}' for date-time-in-the-name",
                                path.display()
                            ),
                        }
                    } else if outcome.kept_name_date {
                        eprintln!(
                            "ftng {COMMAND}: '{}' using date-time from the existing standard name",
                            path.display()
                        );
                    } else if matches!(base_mode, ftng_core::ops::rename::RenameMode::Clean { .. })
                    {
                        eprintln!("ftng {COMMAND}: '{}' cleaned standard name", path.display());
                    }
                } else if matches!(base_mode, ftng_core::ops::rename::RenameMode::Clean { .. }) {
                    eprintln!(
                        "ftng {COMMAND}: '{}' already original name; keeping unchanged",
                        path.display()
                    );
                } else {
                    eprintln!(
                        "ftng {COMMAND}: '{}' already standard name; keeping unchanged",
                        path.display()
                    );
                }
                if let Err(err) = writeln!(output, "{}", outcome.target.display()) {
                    if err.kind() == ErrorKind::BrokenPipe {
                        return Ok(());
                    }
                    return Err(err).context("writing rename output");
                }
            }
            Err(err) => {
                errors += 1;
                eprintln!("ftng {COMMAND}: {err}");
            }
        }
        if increment_manual && let Some(current) = manual_current {
            manual_current = current.checked_add_signed(Duration::seconds(manual_step));
            if manual_current.is_none() {
                errors += 1;
                eprintln!("ftng {COMMAND}: manual date-time overflow");
            }
        }
    }
    if let Err(err) = output.flush() {
        if err.kind() == ErrorKind::BrokenPipe {
            return Ok(());
        }
        return Err(err).context("flushing rename output");
    }
    if errors > 0 {
        bail!("{errors} file(s) failed");
    }
    Ok(())
}

fn run_move(args: MoveArgs) -> Result<()> {
    const COMMAND: &str = "move";
    let target = args.target.unwrap_or_else(|| PathBuf::from("."));
    let targets = ftng_core::ops::r#move::MoveTargets::new(&target, args.arrange, args.dry_run)
        .map_err(anyhow::Error::new)?;
    let inputs = read_paths(args.files, "move")?;

    let stdout = std::io::stdout();
    let mut output = BufWriter::new(stdout.lock());
    let mut errors = 0usize;
    for path in inputs {
        match ftng_core::ops::r#move::move_one(&path, &targets, args.dry_run, args.force) {
            Ok(outcome) => {
                if let Err(err) = writeln!(output, "{}", outcome.target.display()) {
                    if err.kind() == ErrorKind::BrokenPipe {
                        let _ = targets.finish();
                        return Ok(());
                    }
                    return Err(err).context("writing move output");
                }
            }
            Err(err) => {
                errors += 1;
                eprintln!("ftng {COMMAND}: {err}");
            }
        }
    }
    if let Err(err) = targets.finish() {
        errors += 1;
        eprintln!("ftng {COMMAND}: {err}");
    }
    if let Err(err) = output.flush() {
        if err.kind() == ErrorKind::BrokenPipe {
            return Ok(());
        }
        return Err(err).context("flushing move output");
    }
    if errors > 0 {
        bail!("{errors} file(s) failed");
    }
    Ok(())
}

fn read_paths(files: Vec<PathBuf>, operation: &str) -> Result<Vec<PathBuf>> {
    if files.is_empty() {
        read_stdin_paths(operation)
    } else {
        Ok(files)
    }
}

fn read_stdin_paths(_operation: &str) -> Result<Vec<PathBuf>> {
    if std::io::stdin().is_terminal() {
        bail!("expects paths on stdin");
    }
    let stdin = std::io::stdin();
    let mut inputs = Vec::new();
    for line in stdin.lock().lines() {
        let line = line.context("reading stdin")?;
        let line = line.strip_suffix('\r').unwrap_or(&line);
        if !line.is_empty() {
            inputs.push(PathBuf::from(line));
        }
    }
    Ok(inputs)
}

fn run_backup(args: BackupArgs) -> Result<()> {
    const COMMAND: &str = "backup";
    let targets = ftng_core::ops::backup::BackupTargets::new(&args.backup, args.dry_run)
        .map_err(anyhow::Error::new)?;
    let inputs = read_paths(args.files, "backup")?;

    let stdout = std::io::stdout();
    let mut output = BufWriter::new(stdout.lock());
    let mut errors = 0usize;
    for path in inputs {
        match ftng_core::ops::backup::backup_one(&path, &targets, args.dry_run, args.force) {
            Ok(outcome) => {
                if let Err(err) = writeln!(output, "{}", outcome.source.display()) {
                    if err.kind() == ErrorKind::BrokenPipe {
                        return Ok(());
                    }
                    return Err(err).context("writing backup output");
                }
            }
            Err(err) => {
                errors += 1;
                eprintln!("ftng {COMMAND}: {err}");
            }
        }
    }
    if let Err(err) = output.flush() {
        if err.kind() == ErrorKind::BrokenPipe {
            return Ok(());
        }
        return Err(err).context("flushing backup output");
    }
    if errors > 0 {
        bail!("{errors} file(s) failed");
    }
    Ok(())
}

fn run_fixdto(args: FixdtoArgs) -> Result<()> {
    const COMMAND: &str = "fixdto";
    let inputs = read_paths(args.files, "fixdto")?;
    let mut errors = 0usize;
    for path in inputs {
        match ftng_core::ops::fixdto::fixdto_one(&path, args.no_run) {
            Ok(outcome) => {
                let create = if outcome.wrote_create_date {
                    " + CreateDate"
                } else {
                    ""
                };
                let action = if outcome.no_run { "would set" } else { "set" };
                eprintln!(
                    "ftng {COMMAND}: '{}' {action} DateTimeOriginal{create} = {}",
                    path.display(),
                    outcome.date
                );
            }
            Err(err) => {
                errors += 1;
                eprintln!("ftng {COMMAND}: {err}");
            }
        }
    }
    if errors > 0 {
        bail!("{errors} file(s) failed");
    }
    Ok(())
}

fn run_fixfmd(args: FixfmdArgs) -> Result<()> {
    const COMMAND: &str = "fixfmd";
    let inputs = read_paths(args.files, "fixfmd")?;
    let stdout = std::io::stdout();
    let mut output = BufWriter::new(stdout.lock());
    let mut errors = 0usize;
    for path in inputs {
        match ftng_core::ops::fixfmd::fixfmd_one(&path, args.no_run) {
            Ok(outcome) => {
                if let Err(err) = writeln!(output, "{}", outcome.source.display()) {
                    if err.kind() == ErrorKind::BrokenPipe {
                        return Ok(());
                    }
                    return Err(err).context("writing fixfmd output");
                }
            }
            Err(err) => {
                errors += 1;
                eprintln!("ftng {COMMAND}: {err}");
            }
        }
    }
    if let Err(err) = output.flush() {
        if err.kind() == ErrorKind::BrokenPipe {
            return Ok(());
        }
        return Err(err).context("flushing fixfmd output");
    }
    if errors > 0 {
        bail!("{errors} file(s) failed");
    }
    Ok(())
}

fn run_gettags(args: GettagsArgs) -> Result<()> {
    const COMMAND: &str = "gettags";
    let inputs = read_paths(args.files, "gettags")?;
    let stdout = std::io::stdout();
    let mut output = BufWriter::new(stdout.lock());
    let mut errors = 0usize;
    for path in inputs {
        match ftng_core::ops::gettags::render(&path, args.full_dump) {
            Ok(text) => {
                if let Err(err) = output.write_all(text.as_bytes()) {
                    if err.kind() == ErrorKind::BrokenPipe {
                        return Ok(());
                    }
                    return Err(err).context("writing gettags output");
                }
            }
            Err(err) => {
                errors += 1;
                eprintln!("ftng {COMMAND}: {err}");
            }
        }
    }
    if let Err(err) = output.flush() {
        if err.kind() == ErrorKind::BrokenPipe {
            return Ok(());
        }
        return Err(err).context("flushing gettags output");
    }
    if errors > 0 {
        bail!("{errors} file(s) failed");
    }
    Ok(())
}

fn normalize_argv(mut argv: Vec<OsString>) -> (Vec<OsString>, Option<&'static str>) {
    let Some(program) = argv.first().and_then(|arg| Path::new(arg).file_stem()) else {
        return (argv, None);
    };
    let Some(command) = ALIASES
        .iter()
        .find(|(alias, _)| program == OsStr::new(alias))
        .map(|(_, command)| *command)
    else {
        return (argv, None);
    };
    argv.insert(1, OsString::from(command));
    (argv, Some(command))
}

fn is_version_flag(arg: &OsString) -> bool {
    matches!(arg.to_str(), Some("-v" | "-V" | "--version"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_phtools_and_ftools_aliases() {
        assert_eq!(normalize_argv(vec![OsString::from("phls")]).1, Some("ls"));
        assert_eq!(
            ALIASES
                .iter()
                .find(|(alias, _)| *alias == "phrename")
                .map(|(_, command)| *command),
            Some("rename")
        );
    }

    #[test]
    fn inserts_alias_subcommand() {
        let argv = vec![
            OsString::from("/usr/local/bin/phrename"),
            OsString::from("-a"),
            OsString::from("anb"),
        ];
        let (argv, alias) = normalize_argv(argv);
        assert_eq!(alias, Some("rename"));
        assert_eq!(argv[1], OsString::from("rename"));
    }

    #[test]
    fn version_flag_is_recognized() {
        assert!(is_version_flag(&OsString::from("-v")));
        assert!(is_version_flag(&OsString::from("--version")));
        assert!(!is_version_flag(&OsString::from("-a")));
    }
}
