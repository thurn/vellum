//! The system launcher only installs into user-owned directories. Once installed,
//! the desktop host starts directly and takes care of future updates.

#[cfg(unix)]
mod config;
#[cfg(unix)]
mod install;
#[cfg(unix)]
mod launcher;
#[cfg(unix)]
mod preflight;
#[cfg(all(unix, test))]
mod tests;

#[cfg(unix)]
fn main() -> std::process::ExitCode {
    use std::os::unix::process::CommandExt;

    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let headless = std::env::var_os(vellum_dialog::NO_DIALOG).is_some()
        || args
            .iter()
            .any(|arg| arg == "--headless" || arg == "--offscreen");
    let error = match launcher::Options::parse(args).and_then(|options| {
        options.prepare(
            preflight::available,
            &std::sync::atomic::AtomicBool::new(false),
            |_| {},
        )
    }) {
        Ok(mut command) => format!("Could not start Vellum. {}", command.exec()),
        Err(error) => error.to_string(),
    };
    if headless {
        eprintln!("{error}");
    } else {
        vellum_dialog::error("Vellum", &error);
    }
    std::process::ExitCode::FAILURE
}

#[cfg(not(unix))]
fn main() {
    eprintln!("The Vellum Linux launcher requires Linux.");
}
