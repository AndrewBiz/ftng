//! Bootstrap CLI contract tests.

use std::process::Command;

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
fn placeholder_command_fails_explicitly() {
    let output = Command::new(bin()).arg("move").output().unwrap();
    assert!(!output.status.success());
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("not implemented yet"),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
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
