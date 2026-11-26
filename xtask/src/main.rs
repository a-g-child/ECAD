//! Portable, offline local verification; run `cargo xtask full` from the workspace.

mod boundaries;

use std::{
    error::Error,
    path::Path,
    process::{Command, ExitCode},
};

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("check failed: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    let arguments: Vec<_> = std::env::args().skip(1).collect();
    let profile = arguments.first().map(String::as_str).unwrap_or("full");
    let names = arguments.get(1..).unwrap_or_default();
    if (profile == "ui-workflow" && (names.is_empty() || names.iter().any(|s| s.trim().is_empty())))
        || (profile != "ui-workflow" && !names.is_empty())
    {
        return Err("usage: cargo xtask [quick|full|scale|ui|desktop|ui-smoke] or cargo xtask ui-workflow 'test name fragment' ...".into());
    }
    std::env::set_current_dir(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .ok_or("workspace root is missing")?,
    )?;
    if matches!(profile, "ui-smoke" | "ui-workflow") {
        if profile == "ui-smoke" {
            npm(&["run", "build"])?;
        }
        let mut command = Command::new("node");
        command
            .current_dir("apps/desktop")
            .args(["tests/run-workflows.mjs", profile])
            .args(names);
        return execute(command);
    }
    if matches!(profile, "ui" | "desktop") {
        if profile == "ui" {
            cargo(&["test", "--offline", "--locked", "-p", "ecad-bridge"])?;
        }
        npm(&["run", "format:check"])?;
        npm(&["run", "build"])?;
        if profile == "ui" {
            npm(&["test"])?;
        } else {
            cargo(&[
                "fmt",
                "--manifest-path",
                "apps/desktop/src-tauri/Cargo.toml",
                "--",
                "--check",
            ])?;
            cargo(&[
                "clippy",
                "--offline",
                "--locked",
                "--manifest-path",
                "apps/desktop/src-tauri/Cargo.toml",
                "--all-targets",
                "--",
                "-D",
                "warnings",
            ])?;
            cargo(&[
                "test",
                "--offline",
                "--locked",
                "--manifest-path",
                "apps/desktop/src-tauri/Cargo.toml",
            ])?;
        }
        println!(
            "{profile} checks passed on {} / {}",
            std::env::consts::OS,
            std::env::consts::ARCH
        );
        return Ok(());
    }
    if profile == "scale" {
        return cargo(&[
            "run",
            "--offline",
            "--locked",
            "--release",
            "-p",
            "ecad-adapters",
            "--example",
            "scale",
        ]);
    }
    if !matches!(profile, "quick" | "full") {
        return Err(
            "available profiles: quick, full, scale, ui, ui-smoke, ui-workflow, desktop; native interaction automation remains pending".into(),
        );
    }
    boundaries::check()?;
    cargo(&["fmt", "--all", "--", "--check"])?;
    cargo(&[
        "clippy",
        "--offline",
        "--locked",
        "--workspace",
        "--all-targets",
        "--",
        "-D",
        "warnings",
    ])?;
    if profile == "quick" {
        cargo(&["test", "--offline", "--locked", "--workspace", "--tests"])?;
    } else {
        cargo(&[
            "test",
            "--offline",
            "--locked",
            "--workspace",
            "--all-targets",
        ])?;
        cargo(&["test", "--offline", "--locked", "--workspace", "--doc"])?;
        let mut command = cargo_command();
        let existing = std::env::var("RUSTDOCFLAGS").unwrap_or_default();
        command.env("RUSTDOCFLAGS", format!("{existing} -D warnings"));
        command.args(["doc", "--offline", "--locked", "--workspace", "--no-deps"]);
        execute(command)?;
    }
    println!(
        "{profile} checks passed on {} / {}",
        std::env::consts::OS,
        std::env::consts::ARCH
    );
    Ok(())
}

fn cargo_command() -> Command {
    Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()))
}

fn cargo(arguments: &[&str]) -> Result<(), Box<dyn Error>> {
    let mut command = cargo_command();
    command.args(arguments);
    execute(command)
}

fn execute(mut command: Command) -> Result<(), Box<dyn Error>> {
    println!("Running {command:?}");
    let status = command.status()?;
    if !status.success() {
        return Err(format!("{command:?} exited with {status}").into());
    }
    Ok(())
}

fn npm(arguments: &[&str]) -> Result<(), Box<dyn Error>> {
    let mut command = Command::new(if cfg!(windows) { "npm.cmd" } else { "npm" });
    command.current_dir("apps/desktop").args(arguments);
    execute(command)
}
