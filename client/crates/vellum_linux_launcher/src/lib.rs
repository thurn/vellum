//! The system launcher only installs into user-owned directories. Once installed,
//! the desktop host starts directly and takes care of future updates.

#[cfg(unix)]
mod config;
#[cfg(unix)]
mod uninstall;
#[cfg(unix)]
pub use uninstall::uninstall;
#[cfg(unix)]
mod install;
#[cfg(unix)]
mod launcher;
#[cfg(unix)]
mod preflight;
#[cfg(target_os = "linux")]
mod ui;
#[cfg(target_os = "linux")]
pub use ui::{bootstrap, window_icon};

#[cfg(all(unix, test))]
mod tests;

#[cfg(unix)]
pub fn launch() -> std::process::ExitCode {
    use std::os::unix::process::CommandExt;

    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let headless = std::env::var_os(vellum_dialog::NO_DIALOG).is_some()
        || args
            .iter()
            .any(|arg| arg == "--headless" || arg == "--offscreen");
    let error = match launcher::Options::parse(args).and_then(|options| {
        #[cfg(target_os = "linux")]
        if !headless {
            return options.interactive();
        }
        options.prepare(
            launcher::http,
            preflight::available,
            &std::sync::atomic::AtomicBool::new(false),
            |_| {},
        )
    }) {
        Ok(mut command) => format!("Could not start Vellum. {}", command.exec()),
        Err(error)
            if matches!(
                error.downcast_ref(),
                Some(vellum_update::BootstrapError::Cancelled)
            ) =>
        {
            return std::process::ExitCode::SUCCESS;
        }
        Err(error) => error.to_string(),
    };
    if headless || cfg!(target_os = "linux") {
        eprintln!("{error}");
    } else {
        vellum_dialog::error("Vellum", &error);
    }
    std::process::ExitCode::FAILURE
}

#[cfg(not(unix))]
pub fn launch() -> std::process::ExitCode {
    eprintln!("The Vellum Linux launcher requires Linux.");
    std::process::ExitCode::FAILURE
}
