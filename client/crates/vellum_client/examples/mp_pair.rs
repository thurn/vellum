//! `just mp-pair`: a windowless host app and guest app play one whole game over iroh bound to
//! loopback, answering through choices seeded by `--seed`, and print the winner. It plays the
//! game of the `multiplayer` tests (`tests/all/pair.rs`), so the command shows what they check.

#[path = "../tests/all/installed_modes.rs"]
mod installed_modes;
#[path = "../tests/all/pair.rs"]
mod pair;

use pair::{Mode, Policy, Who, Wire};

fn main() -> std::process::ExitCode {
    let mut seed = 1_u64;
    let mut mode = Mode::Constructed;
    let mut arguments = std::env::args().skip(1);
    while let Some(argument) = arguments.next() {
        match argument.as_str() {
            "--seed" => match arguments.next().and_then(|text| text.parse().ok()) {
                Some(value) => seed = value,
                None => return usage("--seed takes a number"),
            },
            "--commander" => mode = Mode::Commander,
            "--dandan" => mode = Mode::Dandan,
            other => return usage(&format!("no option {other}")),
        }
    }
    match pair::play(Wire::Iroh, mode, Policy::Seeded(seed)) {
        Ok(played) => {
            let winner = match played.winner {
                Some(Who::Host) => "the host",
                Some(Who::Guest) => "the guest",
                Some(Who::Agent) => "an AI seat",
                None => "no one (a draw)",
            };
            println!(
                "mp-pair: seed {seed}: {winner} won after {} host and {} guest decisions, {} views sent to the guest",
                played.host_decisions, played.guest_decisions, played.guest_views
            );
            std::process::ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("mp-pair: seed {seed}: {error}");
            std::process::ExitCode::FAILURE
        }
    }
}

fn usage(error: &str) -> std::process::ExitCode {
    eprintln!("mp-pair: {error}\nusage: just mp-pair [--seed N] [--commander | --dandan]");
    std::process::ExitCode::from(2)
}
