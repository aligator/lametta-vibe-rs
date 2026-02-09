use std::error::Error;
use std::fs;
use std::process::{Command, Stdio};

fn run_cmd(program: &str, args: &[&str]) -> Result<(), Box<dyn Error>> {
    let status = Command::new(program)
        .args(args)
        .stdin(Stdio::inherit())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .status()?;

    if !status.success() {
        return Err(format!(
            "command failed: {} {} (status: {})",
            program,
            args.join(" "),
            status
        )
        .into());
    }

    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    fs::create_dir_all("out/src")?;

    run_cmd(
        "cargo",
        &[
            "run",
            "--bin",
            "lametta-rs",
            "--",
            "test.lmt",
            "out/src/generated.rs",
        ],
    )?;
    run_cmd(
        "rustc",
        &["out/src/generated.rs", "-o", "out/generated_bin"],
    )?;
    run_cmd("./out/generated_bin", &[])?;

    Ok(())
}
