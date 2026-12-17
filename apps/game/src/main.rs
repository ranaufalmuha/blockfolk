use std::process::ExitCode;

fn main() -> ExitCode {
    if std::env::args().skip(1).any(|arg| arg == "--web") {
        return run_web();
    }
    blockfolk_game::composition::run();
    ExitCode::SUCCESS
}

#[cfg(not(target_arch = "wasm32"))]
fn run_web() -> ExitCode {
    use std::path::Path;
    use std::process::Command;

    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .unwrap_or(Path::new("."));
    let build = Command::new("trunk")
        .arg("build")
        .current_dir(root)
        .status();
    match build {
        Ok(status) if status.success() => {}
        Ok(status) => {
            eprintln!("trunk build failed with status {status}");
            return ExitCode::FAILURE;
        }
        Err(err) => {
            eprintln!("failed to run trunk build: {err}");
            return ExitCode::FAILURE;
        }
    }
    match Command::new("bash")
        .arg("scripts/serve-web.sh")
        .current_dir(root)
        .status()
    {
        Ok(status) if status.success() => ExitCode::SUCCESS,
        Ok(status) => {
            eprintln!("web server exited with status {status}");
            ExitCode::FAILURE
        }
        Err(err) => {
            eprintln!("failed to start web server: {err}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(target_arch = "wasm32")]
fn run_web() -> ExitCode {
    eprintln!("--web is only available in native builds");
    ExitCode::FAILURE
}
