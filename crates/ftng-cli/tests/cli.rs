//! Bootstrap CLI contract tests.

use std::process::Command;

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_ftng")
}

#[test]
fn version_reports_project_version() {
    let output = Command::new(bin()).arg("--version").output().unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8_lossy(&output.stdout).trim(), "ftng 0.1.0");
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
fn placeholder_command_fails_explicitly() {
    let output = Command::new(bin()).arg("ls").output().unwrap();
    assert!(!output.status.success());
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("not implemented yet"),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}
