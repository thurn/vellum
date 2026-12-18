//! Random games over a named batch of cards, for `just card ingest`'s `fuzz` step: the bar for a
//! supported card includes "fuzz play including the card raises no invariant"
//! (`docs/engine-architecture.md`). A generated scenario plays one card on a small board; only
//! random games show what happens when a batch's cards share a game.
//!
//! `VELLUM_FUZZ_CARDS` names a file of card names, one per line, and `VELLUM_FUZZ_REPORT` the
//! file the test writes, one JSON line per game:
//! `{"pass", "game", "seed", "decks": [[names], [names]], "ok", "failure", "widened", "decisions"}`.
//! A singles game adds `"card"`, the card it plays.
//!
//! - **Pools** (the default). For each pass 0, 1 and 2, the names are ordered by the hash rank
//!   fuzz decks use ([`rank`]), seeded with the pass, and cut into groups of
//!   [`FUZZ_NONBASICS`]. Each group is one deck ([`fuzz_deck_from`]), and deck `2g` plays deck
//!   `2g + 1` with game seed `pass << 32 | g`. A last deck with no partner plays its pass's
//!   deck 0, so every card is in three games. Passes 0 and 1 play both seats with
//!   [`RandomAgent`]; pass 2 plays both with [`GreedyAgent`], the policy rollouts use, which
//!   answers "yes" and takes the first option, and so finds loops uniform play does not.
//! - **Singles** (when `VELLUM_FUZZ_SINGLES` is set, as pass 3). Each card plays 20 games
//!   between two decks of it and basic lands: 10 with `RandomAgent` and 10 with `GreedyAgent`.
//!
//! A game fails as one of `games::random_games_keep_the_invariants` does: a panic (a debug
//! assertion of an invariant among them), a reference naming no object, a decision with no
//! candidate, a repeated state, or a stall for any reason but the turn limit. Each game runs
//! under `catch_unwind`, so one failure does not end the run, and the test itself passes: the
//! report is what the ingest step reads.

use std::collections::HashMap;
use std::fmt::Write as _;
use std::io::Write as _;
use std::panic::{AssertUnwindSafe, catch_unwind};

use crate::common::widening::{Widened, compares_layouts, play_widening};
use crate::common::{agents, dealt};
use vellum_cards::CARDS;
use vellum_cards::decks::{FUZZ_NONBASICS, fuzz_deck_from, rank};
use vellum_engine::card::{CardDef, Supertypes};
use vellum_engine::{Format, GameTable, Outcome, StallReason};
use vellum_search::GreedyAgent;

/// The pool passes: two with random agents, then one with greedy ones.
const PASSES: u64 = 3;

/// The pass number a singles game reports.
const SINGLES_PASS: u64 = PASSES;

/// Games each card plays in singles, half with each agent.
const SINGLES_GAMES: u64 = 20;

/// Plays the batch `VELLUM_FUZZ_CARDS` names and writes a line per game to `VELLUM_FUZZ_REPORT`.
#[test]
#[ignore = "plays the batch a file names: `just card ingest`'s fuzz step runs it"]
fn named_cards_keep_the_invariants() {
    let names = std::env::var("VELLUM_FUZZ_CARDS").expect("VELLUM_FUZZ_CARDS names a file");
    let report = std::env::var("VELLUM_FUZZ_REPORT").expect("VELLUM_FUZZ_REPORT names a file");
    let text = std::fs::read_to_string(&names).expect("the card list");
    let cards: Vec<&'static CardDef> = text
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|name| {
            CARDS
                .get(name)
                .unwrap_or_else(|| panic!("{name}: no card file of that name is built"))
        })
        .collect();
    let mut out = std::io::BufWriter::new(std::fs::File::create(&report).expect("the report"));
    let mut failures = 0;
    let mut games = 0;
    let mut write = |line: Line| {
        games += 1;
        failures += usize::from(line.failure.is_some());
        writeln!(out, "{}", line.json()).expect("a report line");
        out.flush().expect("the report");
    };
    for pass in 0..PASSES {
        for line in pool_pass(pass, &cards) {
            write(line);
        }
    }
    if std::env::var_os("VELLUM_FUZZ_SINGLES").is_some() {
        for (i, &card) in cards.iter().enumerate() {
            for j in 0..SINGLES_GAMES {
                let seed = SINGLES_PASS << 32 | (i as u64 * SINGLES_GAMES + j);
                let deck = fuzz_deck_from(seed, &with_basics(&[card]));
                let mut line = play(seed, [&deck, &deck], j >= SINGLES_GAMES / 2);
                line.pass = SINGLES_PASS;
                line.game = j;
                line.decks = [vec![card.name], vec![card.name]];
                line.card = Some(card.name);
                write(line);
            }
        }
    }
    println!("{failures} of {games} games failed; report in {report}");
}

/// The games of pool pass `pass` over `cards`.
fn pool_pass(pass: u64, cards: &[&'static CardDef]) -> Vec<Line> {
    let mut order = cards.to_vec();
    order.sort_unstable_by_key(|c| (rank(pass, c.name), c.name));
    let groups: Vec<&[&'static CardDef]> = order.chunks(FUZZ_NONBASICS).collect();
    let decks: Vec<_> = groups
        .iter()
        .map(|group| fuzz_deck_from(pass, &with_basics(group)))
        .collect();
    (0..decks.len().div_ceil(2))
        .map(|g| {
            let (a, b) = (
                2 * g,
                if 2 * g + 1 < decks.len() {
                    2 * g + 1
                } else {
                    0
                },
            );
            let seed = pass << 32 | g as u64;
            println!("pass {pass}, game {} of {}", g + 1, decks.len().div_ceil(2));
            let mut line = play(seed, [&decks[a], &decks[b]], pass == PASSES - 1);
            line.pass = pass;
            line.game = g as u64;
            line.decks = [a, b].map(|d| groups[d].iter().map(|c| c.name).collect());
            line
        })
        .collect()
}

/// `cards` and every basic land, as [`fuzz_deck_from`] takes a pool.
fn with_basics(cards: &[&'static CardDef]) -> Vec<&'static CardDef> {
    CARDS
        .cards()
        .iter()
        .copied()
        .filter(|c| c.front().supertypes.contains(Supertypes::BASIC))
        .chain(cards.iter().copied())
        .collect()
}

/// One game's line of the report.
#[derive(Default)]
struct Line {
    pass: u64,
    game: u64,
    seed: u64,
    decks: [Vec<&'static str>; 2],
    card: Option<&'static str>,
    failure: Option<String>,
    widened: Option<&'static str>,
    decisions: Option<u32>,
}

impl Line {
    fn json(&self) -> String {
        let names = |deck: &[&str]| {
            let quoted: Vec<String> = deck.iter().map(|n| quote(n)).collect();
            format!("[{}]", quoted.join(", "))
        };
        let mut s = format!(
            "{{\"pass\": {}, \"game\": {}, \"seed\": {}, \"decks\": [{}, {}], \"ok\": {}, \
             \"failure\": {}, \"widened\": [{}], \"decisions\": {}",
            self.pass,
            self.game,
            self.seed,
            names(&self.decks[0]),
            names(&self.decks[1]),
            self.failure.is_none(),
            self.failure.as_deref().map_or("null".to_owned(), quote),
            self.widened.map_or(String::new(), quote),
            self.decisions.map_or("null".to_owned(), |n| n.to_string()),
        );
        if let Some(card) = self.card {
            let _ = write!(s, ", \"card\": {}", quote(card));
        }
        s.push('}');
        s
    }
}

/// `text` as a JSON string.
fn quote(text: &str) -> String {
    let mut s = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => s.push_str("\\\""),
            '\\' => s.push_str("\\\\"),
            '\n' => s.push_str("\\n"),
            c if u32::from(c) < 0x20 => {
                let _ = write!(s, "\\u{:04x}", u32::from(c));
            }
            c => s.push(c),
        }
    }
    s.push('"');
    s
}

/// Plays game `seed` between `decks`, with greedy agents or random ones, and says how it went.
/// The failure is the first line of what failed it.
fn play(seed: u64, decks: [&[(u8, &'static str)]; 2], greedy: bool) -> Line {
    let played = catch_unwind(AssertUnwindSafe(|| -> Widened {
        let t = GameTable::new(Format::CONSTRUCTED, &CARDS, decks).expect("a legal table");
        let (t, s) = dealt(t, seed);
        let mut kinds = HashMap::new();
        let compare = compares_layouts(seed);
        if greedy {
            let mut greedy = [GreedyAgent::new(&t), GreedyAgent::new(&t)];
            play_widening(&t, s, seed, &mut kinds, compare, &mut greedy)
        } else {
            play_widening(&t, s, seed, &mut kinds, compare, &mut agents(seed))
        }
    }));
    let mut line = Line {
        seed,
        ..Line::default()
    };
    match played {
        Ok(w) => {
            line.widened = w.filled;
            line.decisions = Some(w.decisions);
            if let Outcome::Stalled(reason) = w.outcome
                && !matches!(reason, StallReason::Turns)
            {
                line.failure = Some(format!("stalled on {reason:?} ({:?})", w.ran_out));
            }
        }
        Err(panic) => {
            let text = panic
                .downcast_ref::<String>()
                .map(String::as_str)
                .or_else(|| panic.downcast_ref::<&str>().copied())
                .unwrap_or("a panic with no message");
            line.failure = Some(text.lines().next().unwrap_or_default().to_owned());
        }
    }
    line
}
