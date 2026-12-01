//! Bootstrap CLI contract tests.

use chrono::TimeZone;
use std::io::{ErrorKind, Write};
use std::process::{Command, Stdio};

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_ftng")
}

#[test]
fn version_reports_project_version() {
    let output = Command::new(bin()).arg("--version").output().unwrap();
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        format!("ftng {}", env!("CARGO_PKG_VERSION"))
    );
}

#[test]
fn help_lists_planned_commands() {
    let output = Command::new(bin()).arg("--help").output().unwrap();
    assert!(output.status.success());
    let text = String::from_utf8_lossy(&output.stdout);
    for command in [
        "ls", "rename", "move", "backup", "fixdto", "fixfmd", "gettags",
    ] {
        assert!(text.contains(command), "missing {command} in help:\n{text}");
    }
}

#[test]
fn ls_lists_supported_files_and_skips_hidden() {
    let dir = tempfile::tempdir().unwrap();
    for name in ["a.jpg", "b.CR2", ".hidden.jpg", "note.txt"] {
        std::fs::write(dir.path().join(name), b"").unwrap();
    }
    let output = Command::new(bin())
        .arg("ls")
        .current_dir(dir.path())
        .output()
        .unwrap();
    assert!(output.status.success());
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(text.contains("a.jpg"), "{text}");
    assert!(text.contains("b.CR2"), "{text}");
    assert!(!text.contains(".hidden.jpg"), "{text}");
    assert!(!text.contains("note.txt"), "{text}");
}

#[test]
fn ls_range_and_recursive() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir(dir.path().join("sub")).unwrap();
    std::fs::write(dir.path().join("IMG_0001.jpg"), b"").unwrap();
    std::fs::write(dir.path().join("sub/IMG_0002.jpg"), b"").unwrap();
    std::fs::write(dir.path().join("IMG_0007.jpg"), b"").unwrap();
    let output = Command::new(bin())
        .args(["ls", "-R", "--range", "01..02"])
        .current_dir(dir.path())
        .output()
        .unwrap();
    assert!(output.status.success());
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(text.contains("IMG_0001.jpg"), "{text}");
    assert!(text.contains("IMG_0002.jpg"), "{text}");
    assert!(!text.contains("IMG_0007.jpg"), "{text}");
}

#[test]
fn ls_supported_types_prints_cr2() {
    let output = Command::new(bin())
        .args(["ls", "--supported-types"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(text.lines().any(|line| line == "cr2"), "{text}");
    assert!(text.lines().any(|line| line == "jpg"), "{text}");
}

#[test]
fn rename_changes_author_in_standard_name() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("20130108-124145_OLD DSC03455.JPG");
    std::fs::write(&source, b"").unwrap();
    let output = Command::new(bin())
        .args(["rename", "-a", "anb", source.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let target = dir.path().join("20130108-124145_ANB DSC03455.JPG");
    assert!(target.exists());
    assert!(String::from_utf8_lossy(&output.stdout).contains("ANB"));
}

#[test]
fn rename_dry_run_does_not_rename() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("20130108-124145_OLD DSC03455.JPG");
    std::fs::write(&source, b"").unwrap();
    let output = Command::new(bin())
        .args(["rename", "--dry-run", "-a", "ANB", source.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(source.exists());
    assert!(!dir.path().join("20130108-124145_ANB DSC03455.JPG").exists());
}

#[test]
fn rename_clean_and_shift() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("20130108-124145_ANB DSC03455.JPG");
    std::fs::write(&source, b"").unwrap();
    let output = Command::new(bin())
        .args(["rename", "-c", source.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(dir.path().join("DSC03455.JPG").exists());

    let shifted = dir.path().join("20130108-124145_ANB DSC03455.JPG");
    std::fs::write(&shifted, b"").unwrap();
    let output = Command::new(bin())
        .args(["rename", "-s", "60", shifted.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(dir.path().join("20130108-124245_ANB DSC03455.JPG").exists());
}

#[test]
fn rename_manual_date_with_header_and_step() {
    let dir = tempfile::tempdir().unwrap();
    let first = dir.path().join("a.jpg");
    let second = dir.path().join("b.jpg");
    std::fs::write(&first, b"").unwrap();
    std::fs::write(&second, b"").unwrap();
    let output = Command::new(bin())
        .args([
            "rename",
            "-m",
            "20171029-204805",
            "-s",
            "3600",
            "-a",
            "ANB",
            "-H",
            "EVT ",
            first.to_str().unwrap(),
            second.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(dir.path().join("20171029-204805_ANB EVT a.jpg").exists());
    assert!(dir.path().join("20171029-214805_ANB EVT b.jpg").exists());
}

#[test]
fn rename_manual_keeps_standard_date_and_does_not_advance() {
    let dir = tempfile::tempdir().unwrap();
    let standard = dir.path().join("20130108-124145_OLD DSC03455.JPG");
    let camera = dir.path().join("a.jpg");
    std::fs::write(&standard, b"").unwrap();
    std::fs::write(&camera, b"").unwrap();
    let output = Command::new(bin())
        .args([
            "rename",
            "-m",
            "20171029-204805",
            "-s",
            "3600",
            "-a",
            "ANB",
            standard.to_str().unwrap(),
            camera.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(standard.exists());
    assert!(dir.path().join("20171029-204805_ANB a.jpg").exists());
}

fn run_with_stdin(args: &[&str], input: &str) -> std::process::Output {
    run_with_stdin_at(None, args, input)
}

fn run_with_stdin_at(
    cwd: Option<&std::path::Path>,
    args: &[&str],
    input: &str,
) -> std::process::Output {
    let mut command = Command::new(bin());
    command.args(args);
    if let Some(cwd) = cwd {
        command.current_dir(cwd);
    }
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    if let Err(err) = child.stdin.take().unwrap().write_all(input.as_bytes()) {
        assert_eq!(err.kind(), ErrorKind::BrokenPipe, "write stdin: {err}");
    }
    child.wait_with_output().unwrap()
}

#[test]
fn move_moves_files_to_target() {
    let dir = tempfile::tempdir().unwrap();
    let target = dir.path().join("target");
    std::fs::create_dir(&target).unwrap();
    let source = dir.path().join("photo.JPG");
    std::fs::write(&source, b"x").unwrap();
    let output = run_with_stdin(
        &["move", "-t", target.to_str().unwrap()],
        &format!("{}\n", source.display()),
    );
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(target.join("photo.JPG").exists());
    assert!(!source.exists());
    assert!(String::from_utf8_lossy(&output.stdout).contains("photo.JPG"));
}

#[test]
fn direct_file_arguments_process_files() {
    let dir = tempfile::tempdir().unwrap();

    let moved = dir.path().join("moved.JPG");
    let ignored = dir.path().join("ignored.JPG");
    std::fs::write(&moved, b"m").unwrap();
    std::fs::write(&ignored, b"i").unwrap();
    let target = dir.path().join("target");
    std::fs::create_dir(&target).unwrap();
    let output = run_with_stdin(
        &[
            "move",
            "-t",
            target.to_str().unwrap(),
            moved.to_str().unwrap(),
        ],
        &format!("{}\n", ignored.display()),
    );
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(target.join("moved.JPG").exists());
    assert!(ignored.exists());

    let backed = dir.path().join("backed.JPG");
    let backup_ignored = dir.path().join("backup-ignored.JPG");
    std::fs::write(&backed, b"b").unwrap();
    std::fs::write(&backup_ignored, b"bi").unwrap();
    let backup = dir.path().join("backup");
    let output = run_with_stdin(
        &[
            "backup",
            "-b",
            backup.to_str().unwrap(),
            backed.to_str().unwrap(),
        ],
        &format!("{}\n", backup_ignored.display()),
    );
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(backup.join("backed.JPG").exists());
    assert!(!backup.join("backup-ignored.JPG").exists());

    let stamped = dir.path().join("20010101-010101_ANB direct.JPG");
    let stamp_ignored = dir.path().join("20010101-010101_ANB ignored.JPG");
    std::fs::write(&stamped, b"s").unwrap();
    std::fs::write(&stamp_ignored, b"si").unwrap();
    let output = run_with_stdin(
        &["fixfmd", stamped.to_str().unwrap()],
        &format!("{}\n", stamp_ignored.display()),
    );
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let expected: std::time::SystemTime = chrono::Local
        .with_ymd_and_hms(2001, 1, 1, 1, 1, 1)
        .single()
        .unwrap()
        .into();
    assert_eq!(
        std::fs::metadata(&stamped).unwrap().modified().unwrap(),
        expected
    );
}

#[test]
fn direct_file_arguments_ignore_stdin_on_errors() {
    let dir = tempfile::tempdir().unwrap();
    let direct = dir.path().join("direct-missing.jpg");
    let piped = dir.path().join("piped-missing.jpg");
    let target = dir.path().join("target");
    std::fs::create_dir(&target).unwrap();
    let backup = dir.path().join("backup");

    let check = |command: &str, _args: &[&str], output: std::process::Output| {
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(!output.status.success(), "{command}: {stderr}");
        assert!(
            stderr.contains(direct.to_str().unwrap()),
            "{command} did not process the direct argument:\n{stderr}"
        );
        assert!(
            !stderr.contains(piped.to_str().unwrap()),
            "{command} read stdin despite direct arguments:\n{stderr}"
        );
    };

    check(
        "gettags",
        &["gettags", direct.to_str().unwrap()],
        run_with_stdin(
            &["gettags", direct.to_str().unwrap()],
            &format!("{}\n", piped.display()),
        ),
    );
    check(
        "fixdto",
        &["fixdto", direct.to_str().unwrap()],
        run_with_stdin(
            &["fixdto", direct.to_str().unwrap()],
            &format!("{}\n", piped.display()),
        ),
    );
    check(
        "fixfmd",
        &["fixfmd", direct.to_str().unwrap()],
        run_with_stdin(
            &["fixfmd", direct.to_str().unwrap()],
            &format!("{}\n", piped.display()),
        ),
    );
    check(
        "backup",
        &[
            "backup",
            "-b",
            backup.to_str().unwrap(),
            direct.to_str().unwrap(),
        ],
        run_with_stdin(
            &[
                "backup",
                "-b",
                backup.to_str().unwrap(),
                direct.to_str().unwrap(),
            ],
            &format!("{}\n", piped.display()),
        ),
    );
    check(
        "move",
        &[
            "move",
            "-t",
            target.to_str().unwrap(),
            direct.to_str().unwrap(),
        ],
        run_with_stdin(
            &[
                "move",
                "-t",
                target.to_str().unwrap(),
                direct.to_str().unwrap(),
            ],
            &format!("{}\n", piped.display()),
        ),
    );
}

#[test]
fn move_arranges_raw_and_video() {
    let dir = tempfile::tempdir().unwrap();
    let target = dir.path().join("target");
    std::fs::create_dir(&target).unwrap();
    let raw = dir.path().join("a.CR2");
    let video = dir.path().join("b.MTS");
    std::fs::write(&raw, b"r").unwrap();
    std::fs::write(&video, b"v").unwrap();
    let input = format!("{}\n{}\n", raw.display(), video.display());
    let output = run_with_stdin(
        &["move", "-t", target.to_str().unwrap(), "--arrange"],
        &input,
    );
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(target.join("RAW/a.CR2").exists());
    assert!(target.join("VIDEO/b.MTS").exists());
}

#[test]
fn move_dry_run_does_not_touch_files() {
    let dir = tempfile::tempdir().unwrap();
    let target = dir.path().join("target");
    std::fs::create_dir(&target).unwrap();
    let source = dir.path().join("photo.CR2");
    std::fs::write(&source, b"x").unwrap();
    let output = run_with_stdin(
        &[
            "move",
            "-t",
            target.to_str().unwrap(),
            "--dry-run",
            "--arrange",
        ],
        &format!("{}\n", source.display()),
    );
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(source.exists());
    assert!(!target.join("RAW").exists());
}

#[test]
fn move_rejects_missing_target() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("photo.JPG");
    std::fs::write(&source, b"x").unwrap();
    let target = dir.path().join("missing");
    let output = run_with_stdin(
        &["move", "-t", target.to_str().unwrap()],
        &format!("{}\n", source.display()),
    );
    assert!(!output.status.success());
    assert!(source.exists());
}

#[test]
fn backup_default_dir_and_passthrough() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("photo.JPG");
    std::fs::write(&source, b"x").unwrap();
    let output = run_with_stdin_at(
        Some(dir.path()),
        &["backup"],
        &format!("{}\n", source.display()),
    );
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(dir.path().join("backup/photo.JPG").exists());
    assert!(source.exists());
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        source.to_str().unwrap()
    );
}

#[test]
fn backup_given_dir_and_dry_run() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("photo.JPG");
    std::fs::write(&source, b"x").unwrap();
    let backup = dir.path().join("nested/backup");
    let output = run_with_stdin(
        &["backup", "-b", backup.to_str().unwrap(), "--dry-run"],
        &format!("{}\n", source.display()),
    );
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(!backup.exists());
    assert!(source.exists());

    let output = run_with_stdin(
        &["backup", "-b", backup.to_str().unwrap()],
        &format!("{}\n", source.display()),
    );
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(backup.join("photo.JPG").exists());
}

#[test]
fn backup_refuses_overwrite_without_force() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("photo.JPG");
    std::fs::write(&source, b"new").unwrap();
    let backup = dir.path().join("backup");
    std::fs::create_dir(&backup).unwrap();
    std::fs::write(backup.join("photo.JPG"), b"old").unwrap();
    let output = run_with_stdin(
        &["backup", "-b", backup.to_str().unwrap()],
        &format!("{}\n", source.display()),
    );
    assert!(!output.status.success());
    assert_eq!(std::fs::read(backup.join("photo.JPG")).unwrap(), b"old");
}

#[test]
fn fixdto_rejects_nonstandard_name() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("DSC03313.JPG");
    std::fs::write(&source, b"").unwrap();
    let output = run_with_stdin(&["fixdto"], &format!("{}\n", source.display()));
    assert!(!output.status.success());
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("wrong date-time-in-the-name"),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn fixfmd_sets_mtime_and_passes_path_through() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("20010101-010101_ANB file.JPG");
    std::fs::write(&source, b"x").unwrap();
    let output = run_with_stdin(&["fixfmd"], &format!("{}\n", source.display()));
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        source.to_str().unwrap()
    );
    let expected: std::time::SystemTime = chrono::Local
        .with_ymd_and_hms(2001, 1, 1, 1, 1, 1)
        .single()
        .unwrap()
        .into();
    assert_eq!(
        std::fs::metadata(&source).unwrap().modified().unwrap(),
        expected
    );
}

#[test]
fn fixfmd_no_run_keeps_mtime() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("20010101-010101_ANB file.JPG");
    std::fs::write(&source, b"x").unwrap();
    let before = std::fs::metadata(&source).unwrap().modified().unwrap();
    let output = run_with_stdin(&["fixfmd", "-N"], &format!("{}\n", source.display()));
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        std::fs::metadata(&source).unwrap().modified().unwrap(),
        before
    );
}

#[test]
fn gettags_rejects_broken_file() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("broken.JPG");
    std::fs::write(&source, b"").unwrap();
    let output = run_with_stdin(&["gettags"], &format!("{}\n", source.display()));
    assert!(!output.status.success());
    assert!(!output.stderr.is_empty());
}

fn assert_diagnostic_prefix(output: std::process::Output, command: &str) {
    assert!(
        !output.status.success(),
        "command unexpectedly succeeded: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    let expected = format!("ftng {command}:");
    assert!(
        stderr.lines().any(|line| line.starts_with(&expected)),
        "missing {expected:?} in stderr:\n{stderr}"
    );
    assert!(
        !stderr.lines().any(|line| line.starts_with("ftng:")),
        "generic diagnostic prefix leaked into stderr:\n{stderr}"
    );
}

#[test]
fn runtime_diagnostics_name_canonical_subcommand() {
    let dir = tempfile::tempdir().unwrap();
    let missing = dir.path().join("missing.jpg");

    let output = Command::new(bin())
        .args(["rename", "-a", "anb", missing.to_str().unwrap()])
        .output()
        .unwrap();
    assert_diagnostic_prefix(output, "rename");

    let target = dir.path().join("target");
    std::fs::create_dir(&target).unwrap();
    let output = run_with_stdin(
        &["move", "-t", target.to_str().unwrap()],
        &format!("{}\n", missing.display()),
    );
    assert_diagnostic_prefix(output, "move");

    let backup = dir.path().join("backup");
    let output = run_with_stdin(
        &["backup", "-b", backup.to_str().unwrap()],
        &format!("{}\n", missing.display()),
    );
    assert_diagnostic_prefix(output, "backup");

    for command in ["fixdto", "fixfmd", "gettags"] {
        let output = run_with_stdin(&[command], &format!("{}\n", missing.display()));
        assert_diagnostic_prefix(output, command);
    }
}

#[cfg(unix)]
#[test]
fn alias_diagnostics_use_canonical_subcommand() {
    use std::os::unix::fs::symlink;

    let dir = tempfile::tempdir().unwrap();
    let alias = dir.path().join("phrename");
    symlink(bin(), &alias).unwrap();
    let missing = dir.path().join("missing.jpg");
    let output = Command::new(&alias)
        .args(["-a", "anb", missing.to_str().unwrap()])
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success());
    assert!(
        stderr.lines().any(|line| line.starts_with("ftng rename:")),
        "missing canonical alias prefix:\n{stderr}"
    );
    assert!(
        !stderr.contains("phrename:"),
        "alias name leaked into diagnostics:\n{stderr}"
    );
}

#[cfg(unix)]
#[test]
fn argv0_alias_dispatches_to_command() {
    use std::os::unix::fs::symlink;

    let dir = tempfile::tempdir().unwrap();
    let alias = dir.path().join("phls");
    symlink(bin(), &alias).unwrap();
    std::fs::write(dir.path().join("photo.JPG"), b"x").unwrap();
    let output = Command::new(&alias).arg(dir.path()).output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("photo.JPG"));
}

#[cfg(unix)]
#[test]
fn argv0_alias_version_flag() {
    use std::os::unix::fs::symlink;

    let dir = tempfile::tempdir().unwrap();
    let alias = dir.path().join("phrename");
    symlink(bin(), &alias).unwrap();
    let output = Command::new(&alias).arg("-v").output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        format!("ftng {}", env!("CARGO_PKG_VERSION"))
    );
}

#[test]
fn rename_undo_restores_original_name() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("20130108-124145_ANB DSC03455.JPG");
    std::fs::write(&source, b"").unwrap();
    let output = Command::new(bin())
        .args(["rename", "--undo", source.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(dir.path().join("DSC03455.JPG").exists());
    assert!(!source.exists());
}

#[cfg(unix)]
#[test]
fn ftstd_alias_undo_restores_original_name() {
    use std::os::unix::fs::symlink;

    let dir = tempfile::tempdir().unwrap();
    let alias = dir.path().join("ftstd");
    symlink(bin(), &alias).unwrap();
    let source = dir.path().join("20130108-124145_ANB DSC03455.JPG");
    std::fs::write(&source, b"").unwrap();
    let output = Command::new(&alias)
        .args(["--undo", source.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(dir.path().join("DSC03455.JPG").exists());
}

#[test]
fn move_preserves_leading_space_path_from_stdin() {
    let dir = tempfile::tempdir().unwrap();
    let target = dir.path().join("target");
    std::fs::create_dir(&target).unwrap();
    let name = " leading .jpg";
    let source = dir.path().join(name);
    std::fs::write(&source, b"x").unwrap();
    let output = run_with_stdin(
        &["move", "-t", target.to_str().unwrap()],
        &format!("{}\n", source.display()),
    );
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(target.join(name).exists());
}

#[test]
fn move_duplicate_basenames_keeps_first_and_reports_second() {
    let dir = tempfile::tempdir().unwrap();
    let target = dir.path().join("target");
    std::fs::create_dir(&target).unwrap();
    let first = dir.path().join("a/photo.JPG");
    let second = dir.path().join("b/photo.JPG");
    std::fs::create_dir_all(first.parent().unwrap()).unwrap();
    std::fs::create_dir_all(second.parent().unwrap()).unwrap();
    std::fs::write(&first, b"first").unwrap();
    std::fs::write(&second, b"second").unwrap();
    let input = format!("{}\n{}\n", first.display(), second.display());
    let output = run_with_stdin(&["move", "-t", target.to_str().unwrap()], &input);
    assert!(!output.status.success());
    assert_eq!(std::fs::read(target.join("photo.JPG")).unwrap(), b"first");
    assert!(second.exists());
}

#[test]
fn backup_handles_unicode_and_long_names() {
    let dir = tempfile::tempdir().unwrap();
    let unicode = dir.path().join("фото.jpg");
    let long = dir.path().join(format!("{}.JPG", "a".repeat(180)));
    std::fs::write(&unicode, b"u").unwrap();
    std::fs::write(&long, b"l").unwrap();
    let backup = dir.path().join("backup");
    let input = format!("{}\n{}\n", unicode.display(), long.display());
    let output = run_with_stdin(&["backup", "-b", backup.to_str().unwrap()], &input);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(backup.join("фото.jpg").exists());
    assert!(backup.join(format!("{}.JPG", "a".repeat(180))).exists());
}

#[cfg(unix)]
#[test]
fn move_reports_readonly_target_without_losing_source() {
    use std::os::unix::fs::PermissionsExt;

    let dir = tempfile::tempdir().unwrap();
    let target = dir.path().join("target");
    std::fs::create_dir(&target).unwrap();
    let source = dir.path().join("photo.JPG");
    std::fs::write(&source, b"x").unwrap();
    let mut perms = std::fs::metadata(&target).unwrap().permissions();
    perms.set_mode(0o555);
    std::fs::set_permissions(&target, perms).unwrap();
    let output = run_with_stdin(
        &["move", "-t", target.to_str().unwrap()],
        &format!("{}\n", source.display()),
    );
    let mut perms = std::fs::metadata(&target).unwrap().permissions();
    perms.set_mode(0o755);
    std::fs::set_permissions(&target, perms).unwrap();
    assert!(!output.status.success());
    assert!(source.exists());
}
