//! Repository tasks: `cargo run -p xtask -- dist`.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.as_slice() {
        [task] if task == "dist" => match dist() {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => {
                eprintln!("xtask: {err}");
                ExitCode::FAILURE
            }
        },
        _ => {
            eprintln!("usage: cargo run -p xtask -- dist");
            ExitCode::from(2)
        }
    }
}

fn dist() -> Result<(), String> {
    if !cfg!(target_os = "linux") {
        return Err("dist currently requires a Linux host with musl and mingw-w64".to_string());
    }
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .ok_or("cannot find workspace root")?
        .to_path_buf();
    let dist = root.join("dist");
    fs::create_dir_all(&dist).map_err(|err| format!("create {}: {err}", dist.display()))?;
    clean_dist(&dist)?;

    let linux_target = "x86_64-unknown-linux-musl";
    let windows_target = "x86_64-pc-windows-gnu";
    run(
        &root,
        "cargo",
        &["build", "--locked", "--release", "--target", linux_target],
    )?;
    run(
        &root,
        "cargo",
        &["build", "--locked", "--release", "--target", windows_target],
    )?;

    let linux_bin = root.join("target").join(linux_target).join("release/ftng");
    let windows_bin = root
        .join("target")
        .join(windows_target)
        .join("release/ftng.exe");
    run(&root, "strip", &[path(&linux_bin)?])?;
    run(&root, "x86_64-w64-mingw32-strip", &[path(&windows_bin)?])?;

    let linux_name = format!("ftng-{VERSION}-{linux_target}");
    let windows_name = format!("ftng-{VERSION}-{windows_target}");
    let linux_dir = dist.join(&linux_name);
    let windows_dir = dist.join(&windows_name);
    reset_dir(&linux_dir)?;
    reset_dir(&windows_dir)?;
    copy_common(&root, &linux_dir)?;
    copy_common(&root, &windows_dir)?;
    fs::copy(&linux_bin, linux_dir.join("ftng"))
        .map_err(|err| format!("copy linux binary: {err}"))?;
    fs::copy(&windows_bin, windows_dir.join("ftng.exe"))
        .map_err(|err| format!("copy windows binary: {err}"))?;
    let scripts = linux_dir.join("scripts");
    fs::create_dir_all(&scripts).map_err(|err| format!("create scripts: {err}"))?;
    fs::copy(
        root.join("scripts/install-aliases.sh"),
        scripts.join("install-aliases.sh"),
    )
    .map_err(|err| format!("copy alias installer: {err}"))?;

    let linux_archive = dist.join(format!("{linux_name}.tar.gz"));
    let windows_archive = dist.join(format!("{windows_name}.zip"));
    let _ = fs::remove_file(&linux_archive);
    let _ = fs::remove_file(&windows_archive);
    run(
        &dist,
        "tar",
        &[
            "-czf",
            path(&linux_archive)?,
            "-C",
            path(&dist)?,
            &linux_name,
        ],
    )?;
    run(
        &dist,
        "zip",
        &["-qr", path(&windows_archive)?, &windows_name],
    )?;
    write_sha256(&linux_archive)?;
    write_sha256(&windows_archive)?;

    println!("artifacts in {}", dist.display());
    for archive in [&linux_archive, &windows_archive] {
        println!("  {}", archive.display());
        println!("  {}.sha256", archive.display());
    }
    Ok(())
}

fn clean_dist(dist: &Path) -> Result<(), String> {
    for entry in fs::read_dir(dist).map_err(|err| format!("read {}: {err}", dist.display()))? {
        let entry = entry.map_err(|err| format!("read dist entry: {err}"))?;
        let name = entry.file_name();
        if !name.to_string_lossy().starts_with("ftng-") {
            continue;
        }
        let path = entry.path();
        if path.is_dir() {
            fs::remove_dir_all(&path).map_err(|err| format!("remove {}: {err}", path.display()))?;
        } else {
            fs::remove_file(&path).map_err(|err| format!("remove {}: {err}", path.display()))?;
        }
    }
    Ok(())
}

fn copy_common(root: &Path, target: &Path) -> Result<(), String> {
    for name in ["README.md", "LICENSE"] {
        fs::copy(root.join(name), target.join(name))
            .map_err(|err| format!("copy {name}: {err}"))?;
    }
    Ok(())
}

fn reset_dir(path: &Path) -> Result<(), String> {
    if path.exists() {
        fs::remove_dir_all(path).map_err(|err| format!("remove {}: {err}", path.display()))?;
    }
    fs::create_dir_all(path).map_err(|err| format!("create {}: {err}", path.display()))
}

fn run(cwd: &Path, program: &str, args: &[&str]) -> Result<(), String> {
    let status = Command::new(program)
        .current_dir(cwd)
        .args(args)
        .status()
        .map_err(|err| format!("run {program}: {err}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("{program} exited with {status}"))
    }
}

fn path(path: &Path) -> Result<&str, String> {
    path.to_str()
        .ok_or_else(|| format!("non-UTF8 path: {}", path.display()))
}

fn write_sha256(archive: &Path) -> Result<(), String> {
    let output = Command::new("sha256sum")
        .arg(archive)
        .output()
        .map_err(|err| format!("sha256sum: {err}"))?;
    if !output.status.success() {
        return Err(format!("sha256sum failed for {}", archive.display()));
    }
    let stdout =
        String::from_utf8(output.stdout).map_err(|err| format!("sha256sum output: {err}"))?;
    let hash = stdout
        .split_whitespace()
        .next()
        .ok_or("empty sha256sum output")?;
    let name = archive
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or("non-UTF8 archive name")?;
    let checksum = archive.with_extension(format!(
        "{}.sha256",
        archive
            .extension()
            .and_then(|ext| ext.to_str())
            .unwrap_or("")
    ));
    fs::write(&checksum, format!("{hash}  {name}\n"))
        .map_err(|err| format!("write {}: {err}", checksum.display()))
}
