//! `vellum_scenario timed`, the batch form of [`crate::timed::play`].

use std::io::Write as _;
use std::process::ExitCode;

use crate::timed::{Record, play};

/// Plays the record on each line of standard input, writing each report as it is made.
pub(super) fn run() -> ExitCode {
    let mut out = std::io::stdout().lock();
    for (number, line) in std::io::stdin().lines().enumerate() {
        let read = line.map_err(|e| e.to_string()).and_then(|line| {
            if line.trim().is_empty() {
                return Ok(None);
            }
            serde_json::from_str::<Record>(&line)
                .map(Some)
                .map_err(|e| e.to_string())
        });
        let record = match read {
            Ok(Some(record)) => record,
            Ok(None) => continue,
            Err(e) => {
                eprintln!("vellum_scenario: line {}: {e}", number + 1);
                return ExitCode::FAILURE;
            }
        };
        let report = play(&crate::CARDS, &record);
        let written = serde_json::to_writer(&mut out, &report)
            .map_err(std::io::Error::from)
            .and_then(|()| writeln!(out));
        if let Err(e) = written {
            eprintln!("vellum_scenario: {e}");
            return ExitCode::FAILURE;
        }
    }
    ExitCode::SUCCESS
}
