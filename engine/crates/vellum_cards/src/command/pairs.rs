//! `vellum_scenario pairs [--report FILE] [--json] NAME... | --every N`: plays paired games
//! ([`vellum_scenario::paired_games`]) on each named card's scenarios, or on those of every Nth
//! card. It prints each difference between the game whose alike tokens share a slot and the
//! game where each has its own, then a line for each card that says whether it was tested
//! ([`vellum_scenario::Paired::summary`]), then the totals. `--json` prints instead a list of
//! `{"card", "pairs", "no_stack", "failed", "why", "differs": [..]}`. `--report` writes to FILE
//! instead of standard output, of which `ignite run` shows only the end, and writes the list when
//! FILE ends in `.json`. Exits 1 when any pair
//! differs, and 2 when no card has a name.

use std::fmt::Write as _;
use std::process::ExitCode;

use vellum_card::CardDef;
use vellum_scenario::{Paired, Scenario, without_engine_checks};

use super::{crew, find, usage};
use crate::derive;

/// The scenarios of a card that are played, spread evenly over all of them.
const SCENARIOS: usize = 8;

/// One card's games: what they came to, and what to print of those that differed.
#[derive(Default)]
struct Played {
    paired: Paired,
    differences: Vec<String>,
}

pub(super) fn run(args: &[String]) -> ExitCode {
    let (report, args) = match args {
        [flag, file, rest @ ..] if flag == "--report" => (Some(file), rest),
        _ => (None, args),
    };
    let (json, args) = match args {
        [flag, rest @ ..] if flag == "--json" => (true, rest),
        _ => (false, args),
    };
    let json = json
        || report.is_some_and(|file| {
            std::path::Path::new(file)
                .extension()
                .is_some_and(|extension| extension == "json")
        });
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
    let differ = played.iter().any(|card| !card.differences.is_empty());
    let text = if json {
        listed(&cards, &played)
    } else {
        lines(&cards, &played)
    };
    match report {
        Some(file) => {
            if let Err(e) = std::fs::write(file, text) {
                eprintln!("vellum_scenario: {file}: {e}");
                return ExitCode::from(2);
            }
        }
        None => print!("{text}"),
    }
    if differ {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

/// The differences, a line for each card and the totals.
fn lines(cards: &[&'static CardDef], played: &[Played]) -> String {
    let mut text = String::new();
    for difference in played.iter().flat_map(|card| &card.differences) {
        let _ = writeln!(text, "{difference}");
    }
    for (card, played) in cards.iter().zip(played) {
        let _ = writeln!(text, "{}: {}", card.name, played.paired.summary());
    }
    let pairs: usize = played.iter().map(|card| card.paired.pairs.len()).sum();
    let differences: usize = played.iter().map(|card| card.differences.len()).sum();
    let _ = writeln!(
        text,
        "{} cards, {pairs} pairs of games, {differences} differences",
        cards.len()
    );
    text
}

/// What `--json` prints.
fn listed(cards: &[&'static CardDef], played: &[Played]) -> String {
    let list: Vec<serde_json::Value> = cards
        .iter()
        .zip(played)
        .map(|(card, played)| {
            serde_json::json!({
                "card": card.name,
                "pairs": played.paired.pairs.len(),
                "no_stack": played.paired.no_stack,
                "failed": played.paired.failed,
                "why": played.paired.why,
                "differs": played.differences,
            })
        })
        .collect();
    format!("{}\n", serde_json::json!(list))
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

/// What differs in the paired games of `card`, for its check.
pub(super) fn differences(card: &'static CardDef) -> Vec<String> {
    play(card).differences
}

fn play(card: &'static CardDef) -> Played {
    let mut played = Played::default();
    let mut generated = Vec::new();
    if !derive::has_custom_body(card) {
        match std::panic::catch_unwind(|| without_engine_checks(|| derive::for_card(card))) {
            Ok(derived) => {
                generated = derived.scenarios;
                for failure in derived.failures {
                    played.paired.fail(failure);
                }
            }
            Err(_) => played.paired.fail("panic while generating the scenarios"),
        }
    }
    let all: Vec<&Scenario> = crate::written_scenarios_for(card.name)
        .iter()
        .chain(&generated)
        .collect();
    let seed = seed(card.name);
    for scenario in spread(&all) {
        let board = vellum_scenario::paired_games(&crate::CARDS, scenario, seed);
        for pair in &board.pairs {
            let Some(difference) = &pair.difference else {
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
        played.paired.add(board);
    }
    played
}
