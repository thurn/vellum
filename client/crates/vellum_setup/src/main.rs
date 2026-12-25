//! `VellumSetup.exe`. See `AGENTS.md` beside this crate before you change it.
#![cfg_attr(windows, windows_subsystem = "windows")]

use std::process::ExitCode;

#[cfg(windows)]
fn main() -> ExitCode {
    use vellum_setup::install::{Options, run};

    let options = Options::parse(std::env::args_os().skip(1));
    let silent = options.silent;
    match run(options) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            if silent {
                eprintln!("{error}");
            } else {
                vellum_dialog::error("Vellum", &error);
            }
            ExitCode::FAILURE
        }
    }
}

#[cfg(not(windows))]
fn main() -> ExitCode {
    eprintln!("The Vellum installer requires Windows.");
    ExitCode::FAILURE
}
