//! Paired games over whole four-seat Commander games: each is played once with alike tokens
//! sharing a slot and once with a slot each ([`paired_game`]), and the two must stay alike. The
//! decks create many tokens. proptest generates the seed and the choices of each game, and
//! shrinks a game whose two plays differ to the fewest choices that still tell them apart.
//! `VELLUM_FUZZ_GAMES=<n>` plays more games, as `just fuzz` does.
//! `VELLUM_PAIRS_GAME="<seed> <choices>"`, with the seed and the choices a failure printed,
//! plays that one game again.

use std::cell::Cell;

use crate::common::{COMMANDER_FORMAT, GameSeed, first_seed, games};
use crate::shrink::{print_line, rng};
use proptest::collection::vec;
use proptest::prelude::*;
use proptest::test_runner::{Config, TestError, TestRunner};
use vellum_card_names::decks::{TEST_DECKS, named};
use vellum_cards::decks::fuzz_deck_from;
use vellum_cards::{CARDS, names};
use vellum_engine::card::CardDef;
use vellum_engine::state::Flag;
use vellum_engine::{GameTable, Large, State};
use vellum_scenario::paired_game;
use vellum_test_files::overlong::{max_shrink_ms, out_of_time};

const SEATS: usize = 4;

const COMMANDERS: [&str; SEATS] = [
    names::ADELINE_RESPLENDENT_CATHAR,
    names::URZA_LORD_HIGH_ARTIFICER,
    names::REKI_THE_HISTORY_OF_KAMIGAWA,
    names::GRISELBRAND,
];

/// The most choices a game is generated with: enough for each of four players to take the turns
/// that it takes to gather tokens.
const MOST_CHOICES: usize = 3000;

fn creates_tokens(card: &CardDef) -> bool {
    format!("{:?}", card.faces).contains("CreateToken")
}

/// The decks that tables are seated from: the test decks that create tokens, and the cards that
/// random decks of token makers are dealt from, with the basic lands.
struct Decks {
    listed: Vec<Vec<(u8, &'static str)>>,
    makers: Vec<&'static CardDef>,
}

impl Decks {
    fn new() -> Decks {
        let listed = TEST_DECKS
            .iter()
            .map(|key| named(key).expect("a test deck").list)
            .filter(|list| {
                list.iter()
                    .any(|(_, name)| CARDS.get(name).is_some_and(creates_tokens))
            })
            .map(<[_]>::to_vec)
            .collect();
        let makers = CARDS
            .cards()
            .iter()
            .copied()
            .filter(|c| {
                c.front()
                    .supertypes
                    .contains(vellum_engine::card::Supertypes::BASIC)
                    || creates_tokens(c)
            })
            .collect();
        Decks { listed, makers }
    }

    /// A four-seat Commander table for `seed`: the test decks on even seeds and random decks of
    /// token makers on odd ones.
    fn table(&self, seed: u64) -> GameTable {
        let shift = usize::try_from(seed / 2 % 64).expect("seat offset");
        let decks: Vec<_> = (0..SEATS)
            .map(|i| {
                let list = if seed.is_multiple_of(2) && !self.listed.is_empty() {
                    self.listed[(i + shift) % self.listed.len()].clone()
                } else {
                    fuzz_deck_from(seed.wrapping_add((i as u64) << 32), &self.makers)
                };
                (list, [(1u8, COMMANDERS[(i + shift) % SEATS])])
            })
            .collect();
        let lists: Vec<_> = decks.iter().map(|(list, _)| list.as_slice()).collect();
        let leaders: Vec<_> = decks.iter().map(|(_, leader)| leader.as_slice()).collect();
        GameTable::with_commanders(COMMANDER_FORMAT, &CARDS, &lists, &leaders, &[])
            .expect("a commander table")
    }
}

/// Runs `cases` paired games and returns the seed and choices that proptest shrank a difference
/// to, with what differs. Passes `emit` the first failing game before shrinking it.
fn shrink(
    cases: u32,
    shrink_iters: u32,
    plant: fn(&mut State<Large>),
    emit: impl Fn(String),
) -> Option<(u64, Vec<u16>, String)> {
    let config = Config {
        cases,
        failure_persistence: None,
        max_shrink_iters: shrink_iters,
        max_shrink_time: max_shrink_ms(),
        ..Config::default()
    };
    let mut runner = TestRunner::new_with_rng(config, rng());
    let generated = (0..u64::from(u32::MAX), vec(any::<u16>(), 0..MOST_CHOICES));
    let decks = Decks::new();
    let reported = Cell::new(false);
    let thread = std::thread::current();
    let test = thread.name().unwrap_or("");
    let played = Cell::new(false);
    let result = runner.run(&generated, |(seed, choices)| {
        // A search that has used its time counts the games it has left as passed.
        if played.replace(true) && !reported.get() && out_of_time() {
            return Ok(());
        }
        let _game = GameSeed::new(seed);
        let Some(difference) = paired_game(&decks.table(seed), seed, &choices, plant) else {
            return Ok(());
        };
        let why = format!(
            "{}\nafter {}",
            difference.what,
            difference.choices.join("\nafter ")
        );
        if !reported.replace(true) {
            emit(format!(
                "first failure fuzz::{test} seed {seed}: {why}\nchoices {choices:?}"
            ));
        }
        Err(TestCaseError::fail(why))
    });
    match result {
        Ok(()) => None,
        Err(TestError::Fail(why, (seed, choices))) => Some((seed, choices, why.to_string())),
        Err(TestError::Abort(why)) => panic!("fuzzing stopped: {why}"),
    }
}

/// Four-seat Commander games play alike whether alike tokens share a slot or not. The nightly's
/// `just fuzz` plays it at length; no check runs it.
#[test]
#[ignore = "pairs of whole Commander games: `just fuzz` plays them"]
fn paired_games_play_alike() {
    if let Ok(game) = std::env::var("VELLUM_PAIRS_GAME") {
        let mut numbers = game
            .split(|c: char| !c.is_ascii_digit())
            .filter(|n| !n.is_empty());
        let seed = numbers.next().expect("a seed").parse().expect("a seed");
        let choices: Vec<u16> = numbers.map(|n| n.parse().expect("a choice")).collect();
        let difference = paired_game(&Decks::new().table(seed), seed, &choices, |_| {});
        assert_eq!(difference, None);
        return;
    }
    let cases = u32::try_from(games(4)).expect("a game count");
    if let Some((seed, choices, why)) = shrink(cases, 100_000, |_| {}, print_line) {
        panic!(
            "seed {seed} of the run from {}, {} choices {choices:?}: {why}",
            first_seed(),
            choices.len()
        );
    }
}

/// A stack bug planted in the game with shared slots (only a token stack becomes tapped) is
/// found, and shrunk to fewer choices than the game that first showed it.
#[test]
#[ignore = "shrinks pairs of whole Commander games: `just fuzz` plays it"]
fn a_planted_stack_bug_is_found_and_shrunk() {
    fn plant(s: &mut State<Large>) {
        let stack =
            s.battlefield().iter().copied().find(|&slot| {
                s.multiplicity(slot) > 1 && !s.object(slot).flags().has(Flag::Tapped)
            });
        if let Some(slot) = stack {
            s.board().set_tapped(slot, true);
        }
    }
    let first = std::cell::RefCell::new(String::new());
    let found = shrink(64, 100, plant, |line| *first.borrow_mut() = line);
    let (_, choices, why) = found.expect("a planted bug is found");
    assert!(why.contains("the boards"), "{why}");
    let first = first.into_inner();
    let (_, before) = first
        .rsplit_once("choices ")
        .expect("the first failure's choices");
    assert!(choices.len() < before.split(',').count(), "{choices:?}");
}
