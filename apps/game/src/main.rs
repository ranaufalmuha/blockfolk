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
    let address = std::env::var("HOST").unwrap_or_else(|_| "0.0.0.0".into());
    let port = std::env::var("PORT").unwrap_or_else(|_| "8080".into());
    let serve = Command::new("trunk")
        .args(["serve", "--release", "--address", &address, "--port", &port])
        .args([
            "--watch",
            "apps/game",
            "--watch",
            "crates",
            "--watch",
            "web",
        ])
        .args(["--watch", "Cargo.toml", "--watch", "Trunk.toml"])
        .current_dir(root)
        .status();
    match serve {
        Ok(status) if status.success() => ExitCode::SUCCESS,
        Ok(status) => {
            eprintln!("trunk serve failed with status {status}");
            ExitCode::FAILURE
        }
        Err(err) => {
            eprintln!("failed to run trunk serve: {err}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(target_arch = "wasm32")]
fn run_web() -> ExitCode {
    eprintln!("--web is only available in native builds");
    ExitCode::FAILURE
}
