//! `vellum_scenario pairs [--report FILE] NAME... | --every N`: plays paired games
//! ([`vellum_scenario::paired_games`]) on each named card's scenarios, or on those of every Nth
//! card, and prints each difference between the game whose alike tokens share a slot and the
//! game where each has its own. `--report` writes to FILE instead of standard output, of which
//! `ignite run` shows only the end. Exits 1 when it prints one, and 2 when no card has a name.

use std::fmt::Write as _;
use std::process::ExitCode;

use vellum_card::CardDef;
use vellum_scenario::{Scenario, without_engine_checks};

use super::{crew, find, usage};
use crate::derive;

/// The scenarios of a card that are played, spread evenly over all of them.
const SCENARIOS: usize = 8;

/// One card's games: how many pairs were played, and what to print of those that differed.
#[derive(Default)]
struct Played {
    pairs: usize,
    differences: Vec<String>,
}

pub(super) fn run(args: &[String]) -> ExitCode {
    let (report, args) = match args {
        [flag, file, rest @ ..] if flag == "--report" => (Some(file), rest),
        _ => (None, args),
    };
    let cards: Vec<&'static CardDef> = match args {
        [flag, every] if flag == "--every" => {
            let Ok(every) = every.parse::<std::num::NonZeroUsize>() else {
                return usage();
            };
            (crate::CARDS.cards().iter().step_by(every.get()))
                .copied()
                .collect()
        }
        [] => return usage(),
        names => {
            let mut cards = Vec::new();
            for name in names {
                let Some(card) = find(name) else {
                    eprintln!("vellum_scenario: no card is named {name}");
                    return ExitCode::from(2);
                };
                cards.push(card);
            }
            cards
        }
    };
    // A panic of the engine is a difference, printed with its card rather than as it happens.
    std::panic::set_hook(Box::new(|_| {}));
    let played = crew().map(&cards, |card| play(card));
    let pairs: usize = played.iter().map(|card| card.pairs).sum();
    let differences: Vec<&String> = played.iter().flat_map(|card| &card.differences).collect();
    let mut text = String::new();
    for difference in &differences {
        let _ = writeln!(text, "{difference}");
    }
    let _ = writeln!(
        text,
        "{} cards, {pairs} pairs of games, {} differences",
        cards.len(),
        differences.len()
    );
    match report {
        Some(file) => {
            if let Err(e) = std::fs::write(file, text) {
                eprintln!("vellum_scenario: {file}: {e}");
                return ExitCode::from(2);
            }
        }
        None => print!("{text}"),
    }
    if differences.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

/// The seed of a card's games, from its name alone, so that a difference repeats (FNV-1a).
fn seed(name: &str) -> u64 {
    name.bytes().fold(0xCBF2_9CE4_8422_2325, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x100_0000_01B3)
    })
}

/// Up to [`SCENARIOS`] of `all`, evenly spaced, the first and the last among them.
fn spread<T: Copy>(all: &[T]) -> Vec<T> {
    if all.len() <= SCENARIOS {
        return all.to_vec();
    }
    (0..SCENARIOS)
        .map(|i| all[i * (all.len() - 1) / (SCENARIOS - 1)])
        .collect()
}

fn play(card: &'static CardDef) -> Played {
    let generated = if derive::has_custom_body(card) {
        Vec::new()
    } else {
        std::panic::catch_unwind(|| without_engine_checks(|| derive::for_card(card).scenarios))
            .unwrap_or_default()
    };
    let all: Vec<&Scenario> = crate::written_scenarios_for(card.name)
        .iter()
        .chain(&generated)
        .collect();
    let seed = seed(card.name);
    let mut played = Played::default();
    for scenario in spread(&all) {
        for pair in vellum_scenario::paired_games(&crate::CARDS, scenario, seed) {
            played.pairs += 1;
            let Some(difference) = pair.difference else {
                continue;
            };
            let mut text = format!(
                "{}: {} as three tokens, in \"{}\", seed {seed}\n  {}",
                card.name, pair.permanent, scenario.name, difference.what
            );
            for choice in &difference.choices {
                let _ = write!(text, "\n  after {choice}");
            }
            played.differences.push(text);
        }
    }
    played
}
