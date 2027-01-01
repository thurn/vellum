//! Fuzz games that shrink. A game is a seed, which deals two fuzz decks and draws
//! the game's randomness, and the choices taken at its decisions, each an index taken modulo
//! the decision's candidate count; it plays until its choices run out or it ends. proptest
//! generates the choices, and when a game breaks the property (an invariant or a reference
//! violated or a panic) it shrinks them to the fewest that still break it
//! and the test prints that game as a scenario to paste into a card's file.
//! `VELLUM_FUZZ_GAMES=<n>` plays more games, as `just fuzz` does, and `VELLUM_FUZZ_FIRST_SEED=<n>`
//! plays ones that no run from another seed played.
//!
//! Games are played under the exact profile with forced questions stopping too, as the
//! scenario runner plays them, so that the printed scenario takes the same decisions. The
//! smart profile and the large layout are fuzzed by `games.rs`.

use std::cell::{Cell, RefCell};
use std::fmt::Write;
use std::panic::{AssertUnwindSafe, catch_unwind};

use crate::common::{GameSeed, SHARED_ZONES_FORMAT, first_seed, games};
use proptest::collection::vec;
use proptest::prelude::*;
use proptest::test_runner::{Config, RngAlgorithm, TestError, TestRng, TestRunner};
use vellum_cards::decks::{fuzz_deck, pool_deck, shared_deck};
use vellum_cards::{CARDS, names};
use vellum_engine::{
    Choice, Decision, DecisionKind, Format, GameTable, Profile, Replay, Scratch, Seat, State, Step,
    Stops, Zone, ZoneKey, apply, next,
};
use vellum_exhaust::{Check, invariants};
use vellum_kernel::format::ZoneRule;
use vellum_scenario::{Action, Live, Scenario, answer, describe, script, setup_source, source};
use vellum_test_files::overlong::{max_shrink_ms, out_of_time};

/// The scenario runner's profile: the exact profile, with forced questions stopping too.
const TRACED: Profile = Profile {
    stops: Stops::Forced,
    ..Profile::EXACT
};

/// The most choices a game is generated with: past most random games' ends.
const MOST_CHOICES: usize = 600;

/// A fuzz game: its seed, the cards its decks are dealt from, its format, and the choice at
/// each decision, by index modulo the candidates.
#[derive(Clone, Debug)]
struct Game {
    seed: u64,
    deck: Deck,
    format: Format,
    choices: Vec<u16>,
}

/// The fuzz deck a seed deals: from every implemented card ([`fuzz_deck`]) or from every
/// keystone family together ([`pool_deck`]).
type Deck = fn(u64) -> Vec<(u8, &'static str)>;

impl Game {
    /// The game's table: two decks dealt by `deck`, the second from the seed plus 2^32, or in
    /// the shared-deck format the two joined into its one library ([`shared_deck`]).
    fn table(&self) -> GameTable {
        if self.format.zones() == ZoneRule::SharedLibraryAndGraveyard {
            let deck = shared_deck(self.seed, self.deck);
            return GameTable::new(self.format, &CARDS, [deck.as_slice(), &[]]).unwrap();
        }
        let decks = [
            (self.deck)(self.seed),
            (self.deck)(self.seed.wrapping_add(1 << 32)),
        ];
        GameTable::new(
            self.format,
            &CARDS,
            [decks[0].as_slice(), decks[1].as_slice()],
        )
        .unwrap()
    }

    /// Plays the game, calling `visit` at every decision with the choice it takes, and checks
    /// `check` at every position from the first decision on, the one after the last choice
    /// included. A panic is a failure like any other, so that a replay of a game that panics
    /// still visits each decision before it.
    fn play(
        &self,
        check: Check,
        mut visit: impl FnMut(&GameTable, &State, &Decision, Choice),
    ) -> Result<(), String> {
        let mut i = 0;
        catch_unwind(AssertUnwindSafe(|| {
            let t = self.table();
            let mut s = State::new(&t, self.seed, TRACED).unwrap();
            let mut x = Scratch::new();
            loop {
                let step = next(&mut s, &t, &mut x, &mut Replay);
                check(&t, &s)?;
                let d = match step {
                    Step::Decide(d) => d,
                    // A game that outgrows `Small`'s lists goes on in `Large` in the app,
                    // as a card exiling every other permanent its controller has can make
                    // it do in a long game. `Check` reads only `Small` states, so the game
                    // ends here; `games.rs` fuzzes the widening and holds `Large` to never
                    // running out.
                    Step::Over(_) => return Ok(()),
                };
                if d.is_empty() {
                    return Err(format!("no candidates for {d:?}"));
                }
                let Some(&n) = self.choices.get(i) else {
                    return Ok(());
                };
                let c = Choice(u16::try_from(usize::from(n) % d.len()).unwrap());
                visit(&t, &s, &d, c);
                apply(&mut s, &t, &mut x, &mut Replay, c);
                i += 1;
            }
        }))
        .unwrap_or_else(|panic| {
            Err(panic
                .downcast_ref::<String>()
                .cloned()
                .or_else(|| panic.downcast_ref::<&str>().map(|&m| m.to_owned()))
                .map_or_else(|| "a panic".to_owned(), |m| format!("a panic: {m}")))
        })
        .map_err(|why| format!("after {i} choices: {why}"))
    }

    /// The game with each choice as the index it took, up to where it stops.
    fn taken(&self, check: Check) -> Game {
        let mut choices = Vec::new();
        let _ = self.play(check, |_, _, _, c| choices.push(c.index()));
        Game {
            seed: self.seed,
            deck: self.deck,
            format: self.format,
            choices,
        }
    }

    /// The game as a scenario: from its first priority decision with nothing on the stack.
    /// It records each hand and library as the game dealt them and each choice from that
    /// decision on as an action. What came before (the play-or-draw and the
    /// mulligans) is in comments above it, and choices the vocabulary cannot name or the
    /// runner makes by itself ([`forced`]) are in comments among the actions. It starts a new
    /// random stream from the seed, so a game that shuffles or flips a coin after its first
    /// priority may go another way.
    /// Returns the source and, when the game reached a first priority, the scenario.
    fn scenario(&self, check: Check, why: &str) -> (String, Option<Scenario>) {
        let mut opening = String::new();
        let mut setup: Option<Scenario> = None;
        let (mut actions, mut lines) = (Vec::new(), Vec::new());
        let _ = self.play(check, |t, s, d, c| {
            let taken = match (d.candidates.object(c), d.candidates.option(c)) {
                (Some(slot), _) => s.name(t, slot).to_owned(),
                (_, o) => format!("{o:?}"),
            };
            let taken = format!("{} -> {taken}", describe(t, s, d));
            if setup.is_none() {
                if !starts_scenario(s, d) {
                    let _ = writeln!(opening, "// {taken}");
                    return;
                }
                setup = Some(position(t, s, self.seed));
            }
            if forced(d) {
                lines.push(format!("        // forced: {taken}"));
                return;
            }
            match script(t, s, d, c) {
                Some(action) if answer(t, s, d, &action) == Some(c) => {
                    lines.push(format!("        {},", source(&action)));
                    actions.push(action);
                }
                _ => lines.push(format!("        // not scriptable: {taken}")),
            }
        });
        let Some(scenario) = setup else {
            return (
                format!("{opening}// (no priority decision reached)\n"),
                None,
            );
        };
        let scenario = Scenario {
            name: why.to_owned().leak(),
            ..scenario.actions(actions.leak())
        };
        let mut text = opening;
        text.push_str(&setup_source(&scenario));
        let _ = writeln!(text, "    .actions(&[\n{}\n    ])", lines.join("\n"));
        (text, Some(scenario))
    }
}

/// The first priority with an empty stack is where the printed setup begins. If the active
/// player has no action in their first upkeep, the nonactive player can get the first decision.
fn starts_scenario(s: &State, d: &Decision) -> bool {
    d.kind == DecisionKind::Priority && s.stack().is_empty()
}

/// Whether the scenario runner answers `d` by itself, so that no action may: a question with
/// one answer that is not priority, as a single trigger's order.
fn forced(d: &Decision) -> bool {
    d.len() == 1 && d.kind != DecisionKind::Priority
}

/// The setup of a scenario at position `s` of a game's first priority: each player's life,
/// hand and library, top first, or the one shared library of a shared-deck game. Nothing else
/// is anywhere yet.
fn position(t: &GameTable, s: &State, seed: u64) -> Scenario {
    let names = |p, zone| -> &'static [&'static str] {
        // The names of a hand, which has no order.
        vellum_engine::Slot::all()
            .filter(|&slot| (s.zone(ZoneKey::Of(p, zone))).contains(slot))
            .map(|slot| s.name(t, slot))
            .collect::<Vec<_>>()
            .leak()
    };
    assert!(
        s.battlefield().is_empty()
            && [Seat::P0, Seat::P1].iter().all(|&p| {
                s.zone(ZoneKey::Of(p, Zone::Graveyard)).is_empty()
                    && s.zone(ZoneKey::Of(p, Zone::Exile)).is_empty()
            }),
        "the first priority comes before anything is played"
    );
    let turn = s.turn();
    let mut scenario = Scenario::new("")
        .seed(seed)
        .at(turn.number(), turn.active(), turn.step());
    // The state lists a library bottom first.
    let library = |p| -> &'static [&'static str] {
        s.library(p)
            .iter()
            .rev()
            .map(|&slot| s.name(t, slot))
            .collect::<Vec<_>>()
            .leak()
    };
    for p in [Seat::P0, Seat::P1] {
        scenario = scenario
            .life(p, s.player(p).life())
            .hand(p, names(p, Zone::Hand));
        if !s.shares_zones() {
            scenario = scenario.library(p, library(p));
        }
    }
    if s.shares_zones() {
        // Either player's library is the one shared library.
        scenario = scenario.shared_library(library(Seat::P0));
    }
    scenario
}

/// The generator's randomness: the same for every run, unless `VELLUM_FUZZ_FIRST_SEED` is set,
/// when it starts from that seed so that a run plays games no earlier run did.
pub(crate) fn rng() -> TestRng {
    match first_seed() {
        0 => TestRng::deterministic_rng(RngAlgorithm::ChaCha),
        first => {
            let mut seed = [0u8; 32];
            seed[..8].copy_from_slice(&first.to_le_bytes());
            TestRng::from_seed(RngAlgorithm::ChaCha, &seed)
        }
    }
}

/// How the long searches report: on standard error, which the nightly audit reads as it comes.
#[allow(clippy::needless_pass_by_value)] // The signature `shrink` takes.
pub(crate) fn print_line(line: String) {
    eprintln!("{line}");
}

/// Runs `cases` fuzz games of `deck` under `check`, deterministically, and returns the game
/// proptest shrank a failure to, with why it fails. Passes `emit` the first failing game before
/// shrinking it.
fn shrink(
    cases: u32,
    deck: Deck,
    format: Format,
    check: Check,
    emit: impl Fn(String),
) -> Option<(Game, String)> {
    let config = Config {
        cases,
        failure_persistence: None,
        max_shrink_iters: 100_000,
        max_shrink_time: max_shrink_ms(),
        ..Config::default()
    };
    let mut runner = TestRunner::new_with_rng(config, rng());
    let games = (0..u64::from(u32::MAX), vec(any::<u16>(), 0..MOST_CHOICES)).prop_map(
        move |(seed, choices)| Game {
            seed,
            deck,
            format,
            choices,
        },
    );
    let reported = Cell::new(false);
    let thread = std::thread::current();
    let test = thread.name().unwrap_or("");
    let played = Cell::new(false);
    match runner.run(&games, |game| {
        // A search that has used its time counts the games it has left as passed.
        if played.replace(true) && !reported.get() && out_of_time() {
            return Ok(());
        }
        let _game = GameSeed::new(game.seed);
        game.play(check, |_, _, _, _| {}).map_err(|why| {
            // Shrinking can outlast the search's time limit, and proptest reports nothing
            // before it ends. `tools/src/vellum_tools/ignite/rest.py` reads this line as the
            // search's failure.
            if !reported.replace(true) {
                emit(format!(
                    "first failure fuzz::{test} seed {}: {why}\nchoices {:?}",
                    game.seed, game.choices
                ));
            }
            TestCaseError::fail(why)
        })
    }) {
        Ok(()) => None,
        Err(TestError::Fail(why, game)) => Some((game.taken(check), why.to_string())),
        Err(TestError::Abort(why)) => panic!("fuzzing stopped: {why}"),
    }
}

/// Every prefix of every fuzz game keeps the invariants and plays without a panic. The
/// nightly's `just fuzz` plays it at length; no check runs it.
#[test]
#[ignore = "12 shrinking fuzz games, about 11 CPU seconds in a debug build: `just fuzz` plays it"]
fn fuzz_games_keep_the_invariants() {
    let cases = u32::try_from(games(12)).expect("a game count");
    if let Some((game, why)) = shrink(
        cases,
        fuzz_deck,
        Format::CONSTRUCTED,
        invariants,
        print_line,
    ) {
        let (text, _) = game.scenario(invariants, &why);
        panic!(
            "seed {}, choices {:?}: {why}\n{text}",
            game.seed, game.choices
        );
    }
}

/// The same with decks dealt from every keystone family together ([`pool_deck`]): a game of
/// the pool that breaks an invariant shrinks to the fewest choices that still break it and
/// prints as a scenario, as `families::every_family_together` cannot, since its agents choose
/// rather than replaying a list of choices.
///
/// With `VELLUM_POOL_GAME=<seed>:<choice>,<choice>,...` set, as the pool's exhaustive search
/// (`vellum_cards`' `exhaust` test) prints a failure, it replays that game instead and prints
/// it as a scenario.
#[test]
#[ignore = "shrinking fuzz games of the keystone pool: `just fuzz` plays it"]
fn pool_games_keep_the_invariants() {
    if let Some(spec) = std::env::var("VELLUM_POOL_GAME")
        .ok()
        .filter(|v| !v.is_empty())
    {
        let game = pool_game(&spec);
        let why = game.play(invariants, |_, _, _, _| {}).err();
        let why = why.unwrap_or_else(|| "the game keeps the invariants".to_owned());
        let (text, _) = game.scenario(invariants, &why);
        println!("pool seed {}: {why}\n{text}", game.seed);
        return;
    }
    let cases = u32::try_from(games(12)).expect("a game count");
    if let Some((game, why)) = shrink(
        cases,
        pool_deck,
        Format::CONSTRUCTED,
        invariants,
        print_line,
    ) {
        let (text, _) = game.scenario(invariants, &why);
        panic!(
            "pool seed {}, choices {:?}: {why}\n{text}",
            game.seed, game.choices
        );
    }
}

/// The same in the shared-deck format, with the two decks of a game
/// joined into one library ([`shared_deck`]): from every implemented card, then from every
/// keystone family together. A failure prints as a scenario with a shared library.
#[test]
#[ignore = "shrinking shared-deck fuzz games: `just fuzz` plays them"]
fn shared_games_keep_the_invariants() {
    let cases = u32::try_from(games(12)).expect("a game count");
    for (name, deck) in [("fuzz", fuzz_deck as Deck), ("pool", pool_deck)] {
        if let Some((game, why)) = shrink(cases, deck, SHARED_ZONES_FORMAT, invariants, print_line)
        {
            let (text, _) = game.scenario(invariants, &why);
            panic!(
                "shared {name} seed {}, choices {:?}: {why}\n{text}",
                game.seed, game.choices
            );
        }
    }
}

/// The pool game `spec` names, `<seed>:<choice>,<choice>,...`, the brackets and spaces of a
/// printed list allowed.
fn pool_game(spec: &str) -> Game {
    let (seed, choices) = spec
        .split_once(':')
        .unwrap_or_else(|| panic!("VELLUM_POOL_GAME is not <seed>:<choices>: {spec}"));
    let choices = choices
        .split(|c: char| c == ',' || c.is_whitespace() || c == '[' || c == ']')
        .filter(|c| !c.is_empty())
        .map(|c| c.parse().unwrap_or_else(|_| panic!("not a choice: {c}")))
        .collect();
    Game {
        seed: seed.trim().parse().expect("a seed"),
        deck: pool_deck,
        format: Format::CONSTRUCTED,
        choices,
    }
}

#[test]
fn a_scenario_can_start_with_the_nonactive_players_priority() {
    const SEED: u64 = 335_561_008;
    let game = Game {
        seed: SEED,
        deck: |seed| {
            let card = if seed == SEED {
                names::SWAMP
            } else {
                names::ONCE_UPON_A_TIME
            };
            vec![(12, card)]
        },
        format: Format::CONSTRUCTED,
        choices: vec![0, 0, 0, 1],
    };
    let (text, scenario) = game.scenario(invariants, "the first upkeep");
    let scenario = scenario.unwrap_or_else(|| panic!("{text}"));
    assert_eq!(
        scenario.setup.step,
        vellum_engine::TurnStep::Upkeep,
        "{text}"
    );
    let [action] = scenario.actions else {
        panic!("expected one action\n{text}");
    };
    assert!(
        matches!(
            action,
            Action::Cast {
                player: Seat::P1,
                card: names::ONCE_UPON_A_TIME,
                ..
            }
        ),
        "{text}"
    );
    Live::new(&CARDS, &scenario).unwrap().act(*action).unwrap();
}

/// A deliberately broken invariant, that no card is ever in a graveyard, shrinks to a game of
/// a handful of choices that prints as a scenario reaching the same position. It panics, as
/// the engine's debug assertions do, rather than returning a violation.
#[test]
fn a_broken_invariant_shrinks_to_a_scenario() {
    #[allow(clippy::unnecessary_wraps)] // A `Check`, failing by panicking.
    fn graveyards_stay_empty(_: &GameTable, s: &State) -> Result<(), String> {
        for p in [Seat::P0, Seat::P1] {
            assert!(
                s.zone(ZoneKey::Of(p, Zone::Graveyard)).is_empty(),
                "a card is in P{}'s graveyard",
                p.get()
            );
        }
        Ok(())
    }
    // Every seven includes a cycling card or a fetch land. Either lets a player
    // put a card in the graveyard on turn one. A growing card pool used to change
    // the opening hands and make the shortest failing game take several turns.
    let deck: Deck = |_| {
        vec![
            (4, names::STREET_WRAITH),
            (4, names::VERDANT_CATACOMBS),
            (4, names::SWAMP),
        ]
    };
    let emitted = RefCell::new(Vec::new());
    let (game, why) = shrink(
        4,
        deck,
        Format::CONSTRUCTED,
        graveyards_stay_empty,
        |line| emitted.borrow_mut().push(line),
    )
    .expect("a card reaches a graveyard");
    // The failure is reported once, as the game was generated and not as it was shrunk, so it
    // is known even if shrinking never ends.
    let [first] = emitted.into_inner().try_into().expect("one report");
    assert!(
        first.starts_with("first failure fuzz::shrink::a_broken_invariant")
            && first.contains("graveyard"),
        "{first}"
    );
    let (text, scenario) = game.scenario(graveyards_stay_empty, &why);
    println!("seed {}, choices {:?}\n{text}", game.seed, game.choices);
    assert!(game.choices.len() <= 25, "{:?}\n{text}", game.choices);
    let scenario = scenario.expect("the game reached a priority decision");
    // The game's decisions from its first priority on, as the scenario must meet them.
    assert!(!scenario.actions.is_empty(), "{text}");
    let mut decisions = Vec::new();
    let mut last_was_choice = false;
    let failure = game.play(graveyards_stay_empty, |t, s, d, _| {
        if (starts_scenario(s, d) || !decisions.is_empty()) && !forced(d) {
            last_was_choice = d.len() > 1;
            decisions.push(seen(t, s, d));
        }
    });
    assert_eq!(failure, Err(why.clone()), "{text}");
    assert!(last_was_choice, "the last action must be a choice:\n{text}");
    // An unprintable choice must fail the comparison even if all later actions match.
    assert_eq!(decisions.len(), scenario.actions.len(), "{text}");
    let mut live = Live::new(&CARDS, &scenario).unwrap();
    for (&action, expected) in scenario.actions.iter().zip(&decisions) {
        let Ok(Step::Decide(d)) = live.position(action) else {
            panic!("no decision for {action:?}\n{text}");
        };
        assert_eq!(&seen(live.table(), live.state(), &d), expected, "{text}");
        live.act(action).unwrap_or_else(|f| panic!("{f}\n{text}"));
    }
    live.snapshot().unwrap();
    let player = [Seat::P0, Seat::P1]
        .into_iter()
        .find(|&p| {
            !live
                .state()
                .zone(ZoneKey::Of(p, Zone::Graveyard))
                .is_empty()
        })
        .expect("the scenario reached a graveyard");
    let message = format!("a card is in P{}'s graveyard", player.get());
    assert_eq!(
        why,
        format!("after {} choices: a panic: {message}", game.choices.len()),
        "{text}"
    );
    let panic = catch_unwind(|| graveyards_stay_empty(live.table(), live.state()))
        .expect_err("the scenario must reproduce the same broken invariant");
    assert_eq!(panic.downcast_ref::<String>(), Some(&message), "{text}");
}

/// A decision by names alone, which the scenario's own game shares: who decides what, when,
/// among which candidates as actions, with both hands.
fn seen(t: &GameTable, s: &State, d: &Decision) -> String {
    let names = |mut names: Vec<String>| {
        names.sort_unstable();
        names
    };
    let candidates = names(
        (0..d.len() as u16)
            .map(|c| script(t, s, d, Choice(c)).map_or_else(|| "?".to_owned(), |a| source(&a)))
            .collect(),
    );
    let hands = [Seat::P0, Seat::P1].map(|p| {
        names(
            vellum_engine::Slot::all()
                .filter(|&slot| (s.zone(ZoneKey::Of(p, Zone::Hand))).contains(slot))
                .map(|slot| s.name(t, slot).to_owned())
                .collect(),
        )
    });
    let turn = s.turn();
    format!(
        "turn {} {:?}, P{} {:?}: {candidates:?}; hands {hands:?}",
        turn.number(),
        turn.step(),
        d.player.get(),
        d.kind
    )
}
