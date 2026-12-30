//! Session games that shrink: whole games
//! played through a [`Game`], each update drawn for both seats with its script, in a build with
//! debug assertions on, so that every script is held to the replay check and the rule
//! invariants where it is built (`script/build.rs`). `VELLUM_FUZZ_GAMES=<n>` plays more games,
//! as `just fuzz` does, and `VELLUM_FUZZ_FIRST_SEED=<n>` plays ones no run from another seed
//! played.
//!
//! A game is a seed, which deals two fuzz decks, picks the human's seat and stops and draws the
//! game's randomness, and the choices taken at its decisions in the order the engine asks them
//! of either seat, each an index taken modulo the decision's candidate count: the human answers
//! through the session as a client does, the other seat is an agent reading the same list. It
//! plays until its choices run out or it ends. proptest generates the choices and, when a game
//! panics, shrinks them to the fewest that still do, as `vellum_search`'s `tests/shrink.rs` does
//! for engine games. The first report gives the generated input before shrinking starts.
//! The final report gives the minimized game with the indices actually taken.

use std::cell::Cell;
use std::hash::{DefaultHasher, Hasher};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex, PoisonError};

use proptest::collection::vec;
use proptest::prelude::*;
use proptest::test_runner::{Config, RngAlgorithm, TestError, TestRng, TestRunner};
use vellum_cards::CARDS;
use vellum_cards::decks::{
    FORGETFUL_FISH, fuzz_deck, fuzz_deck_from, keystone_family, pool_deck, shared_deck,
};
use vellum_engine::{
    Choice, Decision, Format, GameTable, Layout, Observation, Profile, SameState, Seat, State,
};
use vellum_protocol::protocol::{OutcomeView, Stall};
use vellum_search::{Agent, AgentDecision};

use vellum_session::{
    CandidateIndex, DecisionId, Game, PlayerView, Prepared, SessionId, Status, StopsSetting,
};
use vellum_test_files::overlong::{Overlong, max_shrink_ms, out_of_time};

/// The most choices a game is generated with: past most random games' ends.
const MOST_CHOICES: usize = 600;

/// The most decisions a session fuzz game may take before failing as stuck in a loop.
const MOST_DECISIONS: usize = 20_000;

/// A fuzz game: its seed, the cards its decks are dealt from, and the choice at each decision,
/// by index modulo the candidates.
#[derive(Clone, Debug)]
struct Fuzz {
    seed: u64,
    deck: Deck,
    /// Whether both players share one library and graveyard dealt from the first deck
    /// (`Format::shared_deck()`).
    shared: bool,
    choices: Vec<u16>,
}

/// The fuzz deck a seed deals: from every implemented card, or from a few keystone families.
type Deck = fn(u64) -> Vec<(u8, &'static str)>;

/// A fuzz deck of the `turn` and `subgames` keystone families' cards with the basic lands: an
/// additional upkeep or combat, a skipped or ended turn, an extra turn, a restart and a
/// subgame, each in every deck.
fn turn_and_game_deck(seed: u64) -> Vec<(u8, &'static str)> {
    let mut cards = keystone_family("turn").expect("the turn family");
    for card in keystone_family("subgames").expect("the subgames family") {
        if !cards.iter().any(|c| c.name == card.name) {
            cards.push(card);
        }
    }
    fuzz_deck_from(seed, &cards)
}

/// A fuzz deck of one keystone family of card shapes and face-down cards, the family chosen by
/// the seed: split cards and fuse, Adventures, prepared and modal double-faced cards, a
/// prototype, transforming, flipping and melding permanents, a Saga, a Class, a Case, a leveler
/// and morph, each family's cards in every deck of it.
fn card_shape_deck(seed: u64) -> Vec<(u8, &'static str)> {
    const FAMILIES: &[&str] = &[
        "split",
        "casting",
        "turn-in-place",
        "meld",
        "sagas",
        "designations",
        "face-down",
    ];
    // The second deck of a game is dealt from the seed plus 2^32 (`Fuzz::session`), so the
    // family comes from the low 32 bits, which both decks share.
    let family = FAMILIES[(seed & 0xFFFF_FFFF) as usize % FAMILIES.len()];
    fuzz_deck_from(seed, &keystone_family(family).expect("a keystone family"))
}

/// A fuzz deck of the `casting` and `combat` keystone families' cards with the basic lands:
/// cascade, casting while searching a library, hand-only cast triggers, multi-blocking,
/// double strike, banding and "bands with other".
fn casting_and_combat_deck(seed: u64) -> Vec<(u8, &'static str)> {
    let mut cards = keystone_family("casting").expect("the casting family");
    for card in keystone_family("combat").expect("the combat family") {
        if !cards.iter().any(|c| c.name == card.name) {
            cards.push(card);
        }
    }
    fuzz_deck_from(seed, &cards)
}

/// The choices of a game as both seats take them, shared by the agent in the other seat and
/// the loop answering the human: the choices to take, and the indices taken so far.
#[derive(Clone, Default)]
struct Picks(Arc<Mutex<(Vec<u16>, Vec<u16>)>>);

impl Picks {
    /// The next choice at a decision of `n` candidates, as an index, or None once the
    /// choices have run out.
    fn take(&self, n: usize) -> Option<u16> {
        let mut picks = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let (choices, taken) = &mut *picks;
        let &choice = choices.get(taken.len())?;
        let index = u16::try_from(usize::from(choice) % n).expect("a candidate index");
        taken.push(index);
        Some(index)
    }

    fn exhausted(&self) -> bool {
        let picks = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        picks.1.len() >= picks.0.len()
    }

    fn taken(&self) -> Vec<u16> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .1
            .clone()
    }
}

impl<L: Layout> Agent<L> for Picks {
    fn choose(&mut self, _: Observation<'_, L>, d: &Decision<L>, _: AgentDecision) -> Choice {
        // The loop stops the game before the agent's decision once the choices have run out.
        Choice(self.take(d.len()).expect("a choice left for the agent"))
    }
}

impl Fuzz {
    fn human(&self) -> Seat {
        if self.seed.is_multiple_of(2) {
            Seat::P0
        } else {
            Seat::P1
        }
    }

    fn stops(&self) -> StopsSetting {
        if (self.seed / 2).is_multiple_of(2) {
            StopsSetting::SMART
        } else {
            StopsSetting::EXACT
        }
    }

    /// The game's session, its other seat playing `picks`.
    fn session(&self, picks: &Picks) -> Game {
        let decks = if self.shared {
            [(self.deck)(self.seed), Vec::new()]
        } else {
            [
                (self.deck)(self.seed),
                (self.deck)(self.seed.wrapping_add(1 << 32)),
            ]
        };
        let format = if self.shared {
            Format::shared_deck()
        } else {
            Format::CONSTRUCTED
        };
        let table =
            GameTable::new(format, &CARDS, [decks[0].as_slice(), decks[1].as_slice()]).unwrap();
        let state = State::new(&table, self.seed, Profile::SMART).unwrap();
        let random = vellum_search::agent("random").unwrap();
        let stand_in = (random.new)(&table, self.seed, vellum_search::Budget::DEFAULT);
        let mut game = Game::prepared(
            Prepared {
                rolls: Vec::new(),
                table,
                state,
                human: self.human(),
                stops: self.stops(),
                agents: Prepared::across(self.human(), Box::new(picks.clone())),
                stand_in,
                hand_over: None,
                scripted: false,
            },
            SessionId(1),
        );
        // Each view keeps the unchanged objects of the one before, and random games are where
        // an object that changed in a way nothing noticed would show.
        game.check_drawings();
        game
    }

    /// Plays the game, drawing each update for both seats, and returns the indices it took
    /// with why it failed, if it did: a panic, a session that refused an answer, or a game
    /// stuck in a loop.
    fn play(&self) -> (Vec<u16>, Result<(), String>) {
        let picks = Picks(Arc::new(Mutex::new((self.choices.clone(), Vec::new()))));
        let played = catch_unwind(AssertUnwindSafe(|| {
            let mut game = self.session(&picks);
            let stop = game.stop_flag();
            let mut decisions = 0usize;
            let mut same_state = SameState::default();
            loop {
                // The agent's next decision is not made: the game shows that it stopped.
                if picks.exhausted() {
                    stop.store(true, Ordering::Relaxed);
                }
                let Some(view) = game.next_view() else {
                    return Ok(());
                };
                game.opponent_view();
                // A player's game lifts the engine's budgets of turns and of decisions per
                // turn, and the session reports a game that passes one instead of ending it
                // (`Game::stalls`). A fuzz game fails there with its seed, as an engine fuzz
                // game stalls, rather than playing on without bound.
                if let Some(stall) = game.stalls().first() {
                    return Err(format!(
                        "passed the engine's budget {:?} in turn {} (seed {})",
                        stall.reason, stall.turn, self.seed
                    ));
                }
                match &view.status {
                    Status::Deciding { decision } => {
                        decisions += 1;
                        if decisions > MOST_DECISIONS {
                            return Err(format!(
                                "exceeded {MOST_DECISIONS} decisions (seed {})",
                                self.seed
                            ));
                        }
                        if let Err(count) = same_state.observe(view_hash(&view)) {
                            return Err(format!(
                                "{count} consecutive decisions left the view unchanged (seed {})",
                                self.seed
                            ));
                        }
                        let Some(index) = picks.take(decision.candidates.len()) else {
                            return Ok(());
                        };
                        let answer = game
                            .answer(decision.id, CandidateIndex(index))
                            .map_err(|e| format!("the session refused an answer: {e:?}"))?;
                        game.choose(answer);
                    }
                    Status::Over {
                        outcome: OutcomeView::Stalled { reason },
                    } if *reason != Stall::Turns => {
                        return Err(format!("stalled on {reason:?} (seed {})", self.seed));
                    }
                    _ => {}
                }
            }
        }))
        .unwrap_or_else(|panic| {
            Err(panic
                .downcast_ref::<String>()
                .cloned()
                .or_else(|| panic.downcast_ref::<&str>().map(|&m| m.to_owned()))
                .map_or_else(|| "a panic".to_owned(), |m| format!("a panic: {m}")))
        });
        let taken = picks.taken();
        let n = taken.len();
        (
            taken,
            played.map_err(|why| format!("after {n} choices: {why}")),
        )
    }
}

fn check_games(deck: Deck, shared: bool) {
    let first = std::env::var("VELLUM_FUZZ_FIRST_SEED").map_or(0, |n| n.parse().expect("a seed"));
    let cases = std::env::var("VELLUM_FUZZ_GAMES").map_or(3, |n| n.parse().expect("a game count"));
    if let Some((game, why)) = shrink(first, cases, deck, shared, |line| eprintln!("{line}")) {
        panic!("minimized {}", report(&game, &why, first, cases));
    }
}

/// The generator's randomness starting from `first`; zero is the fixed default.
fn rng_from(first: u64) -> TestRng {
    if first == 0 {
        return TestRng::deterministic_rng(RngAlgorithm::ChaCha);
    }
    let mut seed = [0u8; 32];
    seed[..8].copy_from_slice(&first.to_le_bytes());
    TestRng::from_seed(RngAlgorithm::ChaCha, &seed)
}

/// Runs the same sequence for each deck and returns the minimized failure, if any.
fn shrink(
    first: u64,
    cases: u32,
    deck: Deck,
    shared: bool,
    emit: impl Fn(String),
) -> Option<(Fuzz, String)> {
    let config = Config {
        cases,
        failure_persistence: None,
        max_shrink_iters: 100_000,
        max_shrink_time: max_shrink_ms(),
        ..Config::default()
    };
    let mut runner = TestRunner::new_with_rng(config, rng_from(first));
    let games = (0..u64::from(u32::MAX), vec(any::<u16>(), 0..MOST_CHOICES)).prop_map(
        move |(seed, choices)| Fuzz {
            seed,
            deck,
            shared,
            choices,
        },
    );
    let thread = std::thread::current();
    let test = thread.name().expect("a named test thread");
    let case = Cell::new(0_u32);
    let attempts = Cell::new(0_u32);
    // Proptest calls the same closure for generated games and shrink attempts. Once it
    // sees a failure, every subsequent call tries to simplify that game.
    let result = runner.run(&games, |game| {
        let attempt = attempts.get();
        if attempt == 0 {
            // A search that has used its time counts the games it has left as passed.
            if out_of_time() && case.get() > 0 {
                return Ok(());
            }
            let n = case.get() + 1;
            case.set(n);
            // Every case, so that the last line printed names a game that never ends.
            emit(format!(
                "session fuzz {test} generator {first} case {n}/{cases} seed {}",
                game.seed
            ));
        } else {
            if attempt == 1 || attempt.is_multiple_of(64) {
                emit(format!(
                    "session fuzz {test} shrinking case {} attempt {attempt} seed {}",
                    case.get(),
                    game.seed
                ));
            }
            attempts.set(attempt + 1);
        }
        let _overlong = Overlong::watch(format!(
            "{test} generator {first} case {} seed {}",
            case.get(),
            game.seed
        ));
        game.play().1.map_err(|why| {
            if attempt == 0 {
                // A later attempt can hang. Print the input and the panic or error before
                // returning to proptest, with only the prefix needed to reproduce it.
                emit(format!(
                    "first failure {}",
                    report(&game, &why, first, case.get())
                ));
                attempts.set(1);
            }
            TestCaseError::fail(why)
        })
    });
    match result {
        Ok(()) => {
            emit(format!(
                "session fuzz {test} passed {} of {cases} cases",
                case.get()
            ));
            None
        }
        Err(TestError::Fail(why, game)) => {
            let (choices, _) = game.play();
            Some((
                Fuzz {
                    seed: game.seed,
                    deck,
                    shared,
                    choices,
                },
                why.to_string(),
            ))
        }
        Err(TestError::Abort(why)) => panic!("fuzzing stopped: {why}"),
    }
}

/// Hashes the position and decision without the transient events and animation script that
/// describe how the view was reached, or the decision id assigned by the session.
fn view_hash(view: &PlayerView) -> u64 {
    struct HashWriter<'a>(&'a mut DefaultHasher);
    impl std::io::Write for HashWriter<'_> {
        fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
            self.0.write(buf);
            Ok(buf.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    let mut normalized = view.clone();
    if let Status::Deciding { decision } = &mut normalized.status {
        decision.id = DecisionId {
            session: SessionId(0),
            seq: 0,
        };
    }
    normalized.events.clear();
    normalized.script = None;
    let mut hasher = DefaultHasher::new();
    serde_json::to_writer(HashWriter(&mut hasher), &normalized)
        .expect("PlayerView serializes to JSON");
    hasher.finish()
}

/// The failure as the test prints it.
fn report(game: &Fuzz, why: &str, first: u64, cases: u32) -> String {
    let stops = if game.stops() == StopsSetting::SMART {
        "smart"
    } else {
        "exact"
    };
    let thread = std::thread::current();
    let test = thread.name().expect("a named test thread");
    format!(
        "{test} generator {first} seed {} (human P{}, {stops} stops): {why}\nchoices {:?}\n\
         repeat generator: (cd engine && VELLUM_FUZZ_FIRST_SEED={first} VELLUM_FUZZ_GAMES={cases} \
         CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS=true CARGO_PROFILE_RELEASE_OVERFLOW_CHECKS=true \
         cargo test --release --locked -p vellum_session_tests --test session {test} -- --exact --nocapture --include-ignored)",
        game.seed,
        game.human().get(),
        game.choices
    )
}

#[test]
fn the_first_panic_survives_an_interrupted_shrink() {
    fn broken_deck(_: u64) -> Vec<(u8, &'static str)> {
        panic!("could not deal the deck")
    }

    let log = std::cell::RefCell::new(Vec::new());
    let (game, why) = shrink(42, 1, broken_deck, false, |line| {
        log.borrow_mut().push(line);
    })
    .expect("every deal panics");
    let log = log.into_inner();
    let seed = log[0].split_once("seed ").unwrap().1;
    // Stop reading at the first shrink attempt, as if it never returned.
    let [_, failure, attempt, ..] = log.as_slice() else {
        panic!("expected a case, a failure and a shrink attempt: {log:?}");
    };
    assert!(attempt.contains("shrinking case 1 attempt 1"));
    assert!(failure.contains(&format!(
        "first failure fuzz::the_first_panic_survives_an_interrupted_shrink generator 42 seed {seed} "
    )));
    assert!(failure.contains("a panic: could not deal the deck"));
    assert!(failure.contains("choices ["));
    assert!(failure.contains("VELLUM_FUZZ_FIRST_SEED=42 VELLUM_FUZZ_GAMES=1"));
    assert_eq!(
        log.iter().filter(|s| s.contains("first failure")).count(),
        1
    );
    assert_eq!(game.seed, 0);
    assert!(why.contains("could not deal the deck"));
}

/// Every script of every update of every fuzz game, for both seats, replays to its view and
/// keeps the rule invariants. Only the nightly's `just fuzz` runs it, at length: in 30 days of
/// slow CI it caught nothing, for about 4.5 CPU seconds a run.
#[test]
#[ignore = "a handful of session games, about 4.5 CPU seconds: `just fuzz` plays them"]
fn session_games_keep_the_script_checks() {
    check_games(fuzz_deck, false);
}

/// The same, with decks dealt from the keystones that change the shape of a turn or a game
/// ([`turn_and_game_deck`]), so that the session's views and scripts meet a repeated step, an
/// ended turn, an extra turn, a restart and a subgame far more often than in decks dealt from
/// every card.
/// The same, with decks dealt from the keystone families of card shapes and face-down cards
/// ([`card_shape_deck`]), so that the session's views and scripts meet split, fused, Adventure,
/// prototyped, transformed, flipped, melded and face-down cards, Sagas, Classes and Cases far
/// more often than in decks dealt from every card.
#[test]
#[ignore = "a handful of session games: `just fuzz` plays them"]
fn card_shape_keystone_games_keep_the_script_checks() {
    check_games(card_shape_deck, false);
}

#[test]
#[ignore = "a handful of session games: `just fuzz` plays them"]
fn turn_and_game_keystone_games_keep_the_script_checks() {
    check_games(turn_and_game_deck, false);
}

#[test]
#[ignore = "a handful of session games: `just fuzz` plays them"]
fn casting_and_combat_keystone_games_keep_the_script_checks() {
    check_games(casting_and_combat_deck, false);
}

/// The same, with decks dealt from every keystone and partner of every family together
/// ([`pool_deck`]), so that the views and scripts meet cards of different families on the
/// battlefield at once, which decks of one family never hold.
#[test]
#[ignore = "a handful of session games: `just fuzz` plays them"]
fn keystone_pool_games_keep_the_script_checks() {
    check_games(pool_deck, false);
}

/// The 80-card shared library of the shared-deck format, whatever the seed.
fn forgetful_fish(_: u64) -> Vec<(u8, &'static str)> {
    FORGETFUL_FISH.to_vec()
}

/// The same, with shared-deck games of [`FORGETFUL_FISH`]: both players draw from one library
/// and put cards in one graveyard, so that every script names the shared piles and the player
/// who acts on them.
#[test]
#[ignore = "a handful of session games: `just fuzz` plays them"]
fn shared_deck_games_keep_the_script_checks() {
    check_games(forgetful_fish, true);
}

/// The shared library of a pool game: the two decks a per-player game of the seed deals from
/// every keystone family together, joined ([`shared_deck`]).
fn shared_pool_deck(seed: u64) -> Vec<(u8, &'static str)> {
    shared_deck(seed, pool_deck)
}

/// The same, with shared-deck games dealt from every keystone family together, so that the
/// views and scripts meet cards of every family leaving and entering the shared piles.
#[test]
#[ignore = "a handful of session games: `just fuzz` plays them"]
fn shared_pool_games_keep_the_script_checks() {
    check_games(shared_pool_deck, true);
}

fn replay(game: &Fuzz) {
    let thread = std::thread::current();
    let test = thread.name().expect("a named test thread");
    eprintln!("session fuzz {test} replaying seed {}", game.seed);
    let (taken, result) = game.play();
    assert_eq!(result, Ok(()), "{}", report(game, "failed", 0, 1));
    eprintln!("session fuzz {test} passed after {} choices", taken.len());
}

/// A game the fuzzer once panicked in, reading face 1 of a one-face card definition. It plays
/// to the end of its choices now, and the session accepts every answer.
#[test]
fn the_game_that_read_an_invalid_face_replays() {
    let game = Fuzz {
        seed: 2_226_390_732,
        deck: fuzz_deck,
        shared: false,
        choices: vec![
            1, 1, 1, 1, 0, 1, 1, 0, 3, 1, 2, 1, 0, 2, 1, 1, 2, 1, 2, 0, 0, 2, 0, 3, 3, 2, 0, 0, 1,
            4, 1, 7, 5, 3, 4, 0, 0, 1, 2, 0, 3, 1, 3, 3, 0, 0, 1, 6, 9, 8, 8, 4, 3, 4, 4, 3, 1, 3,
            1, 1, 5, 5, 3, 1, 3, 0, 2, 4, 0, 2, 0, 0, 0, 0, 5, 1, 7, 0, 0, 5, 0, 1, 3, 2,
        ],
    };
    replay(&game);
}

/// A game the fuzzer once panicked in, with `assertion failed: !remaining.generic.is_zero()`
/// while paying a cost with a unit of mana that paid no part of it.
#[test]
fn the_game_that_overpaid_a_cost_replays() {
    let game = Fuzz {
        seed: 4_086_093_036,
        deck: pool_deck,
        shared: false,
        choices: vec![
            0, 0, 0, 1, 0, 0, 3, 3, 0, 1, 3, 0, 0, 1, 1, 0, 1, 1, 2, 2, 2, 1, 1, 2, 1, 0, 1, 0, 0,
            1, 5, 5, 2, 1, 0, 0, 0, 0, 2, 5, 3, 1, 0, 0, 1, 1, 0, 0, 3, 6, 3, 4, 0, 3, 0, 0, 1, 2,
            2, 1, 0, 2, 0, 2, 1, 0, 0, 4, 1, 1, 2, 0, 0, 2, 0, 3, 3, 1, 1, 0, 1, 1, 1, 4, 1, 0, 0,
            0, 0, 1, 0, 0,
        ],
    };
    replay(&game);
}

/// A game the fuzzer once failed in: a player Forked a Time Stop, and the copy ended the turn.
/// The rules exiled the spells on the stack before they removed an ability there, so the
/// script credited that ability's removal to the copy, which had already ceased to exist.
#[test]
fn the_game_that_forked_a_time_stop_replays() {
    let game = Fuzz {
        seed: 3_812_001_089,
        deck: pool_deck,
        shared: false,
        choices: vec![
            0, 1, 1, 0, 3, 0, 2, 1, 3, 1, 2, 1, 0, 0, 2, 0, 0, 5, 1, 3, 0, 0, 1, 6, 2, 0, 0, 0, 1,
            1, 0, 1, 0, 0, 3, 3, 1, 2, 1, 0, 1, 2, 1, 0, 4, 4, 5, 2, 0, 0, 2, 0, 1, 3, 0, 1, 2, 0,
            2, 0, 0, 1, 1, 3, 1, 1, 0, 1, 4, 4, 4, 4, 2, 0, 0, 1, 0, 0, 2, 0, 1, 0, 1, 1, 0, 1, 0,
            2, 0, 1, 3, 1, 1, 1, 1, 2, 1, 2, 1, 0, 0, 1, 2, 1, 1, 0, 0, 2, 3, 2, 2, 2, 0, 0, 0, 1,
            2, 1, 0, 0, 1, 6, 0, 1, 0, 1, 1, 1, 0, 1, 0, 6, 1, 5, 5, 5, 1, 3, 0, 0, 0, 0, 1, 2, 1,
            0, 0, 0, 12, 11, 3, 1, 5, 3, 0, 0, 0, 2, 0, 5, 0, 1, 1, 4, 0, 0, 1, 3, 0, 2, 3, 1, 4,
            3, 4, 0, 1, 0, 0, 1, 0, 0, 8, 0, 1, 1,
        ],
    };
    replay(&game);
}

/// A game the fuzzer once panicked in with `rules read while dirty`: a player drew a card
/// from a library whose top card a rule change reveals, in an instruction that had already
/// changed the game, and the draw read the rule changes before the layer results were
/// brought up to date.
#[test]
fn the_game_that_drew_with_stale_layers_replays() {
    let game = Fuzz {
        seed: 2_301_711_776,
        deck: fuzz_deck,
        shared: false,
        choices: vec![
            0, 0, 1, 0, 2, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 6, 0, 0, 3, 0, 0, 4, 0, 0, 2, 1, 0, 0, 0,
            3, 0, 1, 0, 0, 1, 4, 3, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 6, 0, 0, 0, 0, 0, 0,
            2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 2, 0, 6, 3, 0, 0, 0, 0, 0, 0, 0, 6, 0, 0, 0,
            0, 0, 2, 0, 0, 0, 1, 0, 1, 3, 3, 3, 0, 5, 0, 0, 4, 3, 1, 1, 0, 0, 2, 0, 3, 0,
        ],
    };
    replay(&game);
}

#[test]
fn the_shared_game_that_read_stale_player_rules_replays() {
    let game = Fuzz {
        seed: 3_786_974_134,
        deck: shared_pool_deck,
        shared: true,
        choices: vec![
            1, 1, 0, 0, 4, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            1, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 1, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 3, 1, 0, 1, 1, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 4, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 1, 1, 0, 0, 0, 0, 0, 0, 1,
            0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 1, 0, 1, 0, 1, 1, 0, 0, 1, 0, 1, 0, 0, 0, 1,
            0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0,
        ],
    };
    replay(&game);
}

#[test]
fn the_shared_game_that_offered_a_refused_card_replays() {
    let game = Fuzz {
        seed: 1_320_112_169,
        deck: shared_pool_deck,
        shared: true,
        choices: vec![
            0, 0, 1, 1, 1, 0, 4, 4, 2, 2, 1, 2, 1, 2, 1, 1, 1, 1, 1, 0, 0, 1, 0, 0, 1, 1, 1, 1, 1,
            1, 3, 0, 2, 0, 0, 1, 0, 1, 1, 2, 1, 0, 0, 1, 0, 2, 0, 0, 0, 1, 1, 1, 0, 1, 1, 0, 1, 1,
            1, 0, 0, 1, 2, 2, 2, 2, 2, 1, 0, 0, 1, 2, 2, 2, 1, 1, 0, 0, 1, 1, 0, 0, 0, 0, 1, 1, 2,
            2, 3, 3, 1, 4, 0, 0, 0, 0, 0, 0, 7, 2, 0, 2, 0, 0, 0, 2, 0, 0, 0, 10, 1, 1, 0, 0,
        ],
    };
    replay(&game);
}

#[test]
fn the_game_that_split_a_token_for_pool_mana_replays() {
    replay(&Fuzz {
        seed: 2_524_593_589,
        deck: pool_deck,
        shared: false,
        choices: vec![
            34955, 37684, 42776, 16803, 12226, 39097, 4388, 24061, 20953, 8065, 52671, 7351, 64147,
            27524, 15092, 28205, 3741, 16767, 7522, 16402, 48009, 31793, 14990, 62752, 42523, 1785,
            46346, 34180, 4089, 15037, 17639, 55053, 19399, 62277, 46065, 42964, 44882, 4736,
            18180, 20998, 47662, 7233, 17980, 40052, 25317, 3214, 18289, 51264, 24976, 5569, 54326,
            33277, 32251, 5950, 13096, 28197, 45214, 14292, 36074, 17746, 47683, 34570, 2914, 4276,
            22155, 22454, 27883, 1917, 60549, 50114, 52770, 46006, 56231, 18857, 7285, 35080,
            32332, 50074, 16489, 15922, 13638, 63413, 12818, 58046, 7798, 22611, 62097, 8418,
            31908, 62445, 50008, 62300, 22922, 38763, 62643, 60643, 1069, 49052, 46047, 35683,
            2713, 58668, 64225, 4123, 13794, 28255, 39197, 40090, 6370, 11494, 35235, 31708, 17469,
            20015, 62018, 43945, 25516, 7118, 41362, 2179, 19362, 6825, 5818, 49648, 55010, 25444,
            54274, 35978, 51374, 25449, 14934, 57011, 33260, 29800, 245, 34555, 46674, 52507,
            19610, 28413, 45626, 36411, 2113, 11384, 56111, 17649, 55352, 60550, 33007, 3448,
            11885, 46779, 26305, 38928, 39135, 52157, 46754, 18865, 19826, 51757, 10143, 32947,
            61980, 57013, 27033, 8831, 30267, 59687, 8617, 481, 14344, 57615, 22059, 13657, 39882,
            23719, 61741, 60075, 24040, 19260, 50180, 979, 54172, 28280, 54007, 41385, 3691, 33856,
            28370, 50304, 5948, 28065, 9754, 43939, 48626, 48786, 56945, 33315, 29979, 33128,
            47667, 11249, 26502, 23162, 30689, 20818, 51121, 10469, 814, 22854, 21302, 1915, 39326,
            47310, 20897, 30270, 39669, 19513, 21711, 36668, 2232, 21923, 3244, 1624, 20442, 48595,
            46146, 4678, 56108, 12282, 3321, 48126, 7662, 36846, 14958, 25470, 33370, 15031, 37468,
            38661, 15216, 52095, 4299, 64437, 53762, 5870, 51645, 49864, 134, 7443, 60178, 23116,
            36175, 57796, 444, 43045, 50735, 53757, 58409, 63974, 19483, 15552, 42641, 39757,
            19387, 53277, 30279, 46093, 7065, 55560, 17441, 12628, 25352, 34613, 26678, 46023,
            15948, 17954, 39024, 33257, 4799, 4876, 48908, 50080, 7020, 4034, 7314, 38721, 27699,
            49484, 12396, 55316, 20692, 35137, 12034, 4565, 14265, 26471, 45573, 6023, 3705, 56984,
            46047, 5728, 30145, 60304, 26451, 58994, 30395, 50065, 45818, 53049, 32923, 49430,
            12744, 30682, 51656, 2865, 44593, 17070, 62978, 24924, 15415, 65428, 48872, 21674,
            22015, 21829, 53945, 13669, 51892, 22939, 36896, 56833, 63551, 32566, 64557, 32154,
            16024, 32422, 65036, 55796, 18311, 14103, 44892, 26939, 24933, 39471, 8817, 46330,
            15939, 30781, 48083, 16715, 35070, 35530, 13013, 39597, 42643, 30620, 38842, 35657,
            7954, 5495, 34964, 54805, 9345, 10189, 28058, 39762, 58700, 7976, 51149, 16776, 57511,
            15670, 17062, 58397, 6781, 33549, 46034, 48962, 25615, 51694, 42656, 1524, 44836,
            27188, 14797, 24538, 50875, 23210, 56668, 29778, 45603, 52341, 44671, 36790, 15319,
            23488, 23940, 30978, 58782, 7988, 65055, 18872, 21710, 51649,
        ],
    });
}

#[test]
fn the_game_that_split_a_token_to_pay_for_an_ability_replays() {
    replay(&Fuzz {
        seed: 977_745_940,
        deck: fuzz_deck,
        shared: false,
        choices: vec![
            53530, 2988, 38169, 2057, 10199, 34131, 5272, 65300, 50851, 39078, 49469, 20953, 44697,
            54408, 104, 27053, 36229, 60806, 17458, 62210, 53284, 65362, 26929, 18229, 20445,
            26627, 57663, 46829, 445, 15363, 18032, 11367, 6716, 14076, 9501, 53383, 5879, 65141,
            18728, 61102, 7494, 50920, 49885, 30729, 50723, 15424, 65171, 56324, 28692, 47198,
            23226, 43900, 60169, 50261, 17284, 7062, 11626, 393, 9291, 30213, 56772, 44397, 50971,
            8302, 19533, 22662, 10183, 48654, 56246, 46786, 49760, 22340, 13145, 60664, 14788,
            31970, 50717, 1760, 28014, 61931, 44043, 11700, 52225, 27115, 23973, 13347, 41995,
            60772, 22967, 18286, 25816, 21449, 60458, 50536, 57701, 9605, 30103, 26568, 53293,
            15521, 41785, 24565, 10438, 5574, 56543, 48483, 51407, 30175, 11225, 49619, 22629,
            40488, 47833, 19348, 37316, 38014, 55388, 13934, 64148, 21109, 41172, 16945, 27620,
            62331, 59543, 30886, 55091, 58297, 6266, 29262, 22292, 39691, 57522, 57997, 9, 8722,
            42526, 31416, 61592, 52784, 9438, 14820, 42019, 17594, 2792, 33317, 3928, 59678, 12667,
            24028, 32116, 40140, 26909, 16617, 15208, 47828, 32153, 63379, 65393, 58814, 35307,
            24804, 27314, 23801, 63653, 23970, 65437, 608, 37629, 27727, 45959, 25439, 12297,
            29626, 57550, 55432, 52947, 31373, 21647, 47525, 47956, 53254, 49365, 64729, 55155,
            26793, 47544, 36583, 55774, 28173, 33445, 7068, 64910, 24836, 57879, 19582, 19136,
            58803, 3005, 60034, 8447, 760, 61211, 33043, 46832, 55948, 259, 55638, 26720, 6953,
            55810, 50166, 8762, 31203, 10021, 29361, 62473, 34946, 13785, 28776, 34488, 16780,
            31646, 47826, 2852, 10813, 11615, 54885, 61644, 36263, 46446, 61819, 20910, 41780,
            9050, 27110, 43656, 40845, 37693, 47339, 17786, 27243, 15831, 47554, 58538, 62582,
            26496, 10397, 27184, 43520, 11555, 34619, 12940, 12118, 26561, 16125, 33595, 14777,
            57578, 20870, 25054, 61245, 51595, 46940, 50185, 36501, 33335, 51456, 25995, 54657,
            18977, 27216, 34141, 56543, 24410, 13380, 28432, 5420, 3376, 16407, 31097, 35859, 4882,
            24199, 30932, 32967, 3099, 10696, 17492, 40639, 33232, 47424, 40523, 501, 13425, 25108,
            23195, 58987, 27830, 54355, 3698, 34561, 18404, 11615, 61481, 60088, 64482, 57224,
            18453, 64277, 43332, 51972, 30076, 31839, 24086, 27977, 63654, 17402, 31907, 11578,
            7396, 36773, 456, 3349, 19981, 19377, 11196, 27354, 19291, 63970, 47162, 7723, 58328,
            14252, 8201, 33382, 46760, 52272, 5927, 57761, 29301, 15829, 15392, 34397, 29648,
            32563, 15420, 63886, 50194, 25718, 37211, 44677, 56272, 61983, 15046, 2353, 48454,
            51562, 19162, 4169, 46314, 47847, 2611,
        ],
    });
}

/// The last pass starts cleanup on turn 31. Both seats see the stopped game before
/// the engine advances again, so the view must already reflect expired effects.
#[test]
fn the_shared_game_stopped_at_cleanup_replays() {
    replay(&Fuzz {
        seed: 2_157_255_466,
        deck: forgetful_fish,
        shared: true,
        choices: vec![
            1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0,
            0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 3, 0, 0, 2,
            0, 0, 1, 1, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 1, 1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 1, 0, 0,
            1, 0, 0, 0, 0, 1, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 5, 3, 0, 0, 0, 0, 0, 0,
            0, 0, 5, 2, 0, 0, 0, 3, 1, 0, 6, 1, 0, 0, 0, 0, 0, 0, 0, 3, 1, 0, 2, 0, 1, 2, 0, 0, 0,
            0, 0, 0, 0, 0, 1, 1, 0, 0, 3, 0, 0, 0, 0, 0, 0, 1, 0, 2, 0, 0, 0, 3, 0, 1, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 0, 1, 0, 0, 0, 0, 1, 0, 1, 0, 3, 0, 1, 0, 0, 0, 0, 0,
            0, 1, 0, 0, 2, 0, 0, 0, 0, 0, 0, 1, 1, 0, 0, 1, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0, 1, 0,
            0, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 2, 0, 0, 1, 0, 1, 0, 0, 2, 0, 0, 0,
            1, 1, 0, 0, 1, 0, 0, 0, 0, 0, 0, 1, 0, 2, 2, 0, 5, 4, 0, 5, 1, 2, 0, 0, 0, 0, 0, 0, 1,
            0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 2, 1, 1, 1, 0, 2, 0, 1, 0, 3, 0, 0, 0, 0, 0, 0, 0, 0, 1,
            0, 0, 1, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 2, 1, 0, 1, 0, 0, 4, 0, 1, 0, 0, 1, 0, 1, 0, 0,
            2, 0, 2, 0, 2, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 7, 2, 5, 3, 3, 0, 1, 1, 0, 0, 0, 0, 0, 0,
            0, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 1, 1, 0, 6, 3, 0, 3, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            2, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0,
        ],
    });
}

/// A game of card-shape decks that the fuzzer once played for over 40 minutes without finishing. Its player tapped lands for mana
/// they never spent until over a dozen mana floated, then had priority with Illusionary Mask's {X}
/// ability. The view's payment preview paid every plan of every value of X on a copy of the
/// game, and each payment's plans, which differ in which floating mana they spend, ran into the
/// thousands, so each view took twice as long as the one before. It plays in seconds now
/// optimized, but unoptimized it takes minutes, so `just fuzz` plays it.
#[test]
#[ignore = "seconds optimized, minutes unoptimized: `just fuzz` plays it"]
fn the_game_that_floated_mana_for_illusionary_mask_replays() {
    let game = Fuzz {
        seed: 191_272_101,
        deck: card_shape_deck,
        shared: false,
        choices: vec![
            0, 0, 1, 0, 0, 1, 1, 0, 3, 4, 0, 2, 0, 5, 7, 4, 0, 3, 0, 3, 7, 0, 1, 1, 0, 1, 8, 2, 5,
            1, 4, 2, 0, 1, 0, 4, 0, 6, 5, 5, 2, 0, 0, 3, 7, 0, 8, 5, 1, 5, 1, 3, 2, 0, 1, 1, 1, 0,
            1, 9, 9, 5, 6, 0, 1, 3, 1, 4, 0, 1, 0, 1, 1, 0, 2, 7, 5, 1, 9, 0, 1, 1, 0, 0, 2, 0, 0,
            6, 2, 10, 2, 0, 3, 0, 2, 0, 7, 9, 7, 3, 4, 3, 0, 1, 0, 1, 1, 5, 1, 5, 1, 0, 4, 0, 12,
            0, 1, 7, 8, 1, 0, 4, 4, 1, 1, 0, 2, 1, 4, 0, 2, 1, 1, 3, 4, 1, 5, 0, 3, 0, 1, 5, 2, 4,
            4, 2, 2, 2, 0, 2, 0, 6, 10, 2, 0, 0, 6, 8, 0, 0, 0, 3, 10, 4, 6, 1, 3, 0, 0, 3, 0, 3,
            1, 0, 4, 6, 7, 6, 1, 3, 5, 0, 0, 4, 1, 1, 1, 1, 1, 1, 3, 0, 3, 0, 9, 4, 15, 1, 4, 1, 4,
            4, 2, 1, 0, 1, 0, 1, 1, 0, 1, 0, 1, 1, 1, 0, 1, 1, 6, 5, 0, 1, 12, 9, 11, 9, 0, 1, 1,
            5, 12, 6, 3, 3, 3, 1, 14, 6, 2, 0, 1, 1, 1, 0, 3, 0, 7, 11, 8, 6, 6, 5, 9, 0, 1, 0, 2,
            5, 3, 3, 4, 3, 0, 4, 0, 0, 0, 1, 0, 1, 1, 0, 5, 13, 6, 3, 4, 4, 0, 1, 0, 0, 1, 2, 12,
            13, 4, 1, 3, 0, 0, 0, 9, 4, 3, 5, 2, 1, 10, 0, 3, 3, 5, 5, 4, 0, 2, 0, 1, 1, 0, 3, 5,
            4, 8, 5, 3, 5, 6, 7, 4, 5, 3, 6, 7, 5, 2, 2, 5, 4, 0, 1, 2, 2, 0, 5, 4, 1, 14, 1, 1, 0,
            0, 0, 7, 4, 4, 8, 7, 1, 4, 9, 7, 1, 9, 4, 4, 1, 8, 3, 2, 0, 1, 1, 0, 2, 1, 6, 1, 1, 1,
            5, 0, 1, 1, 14, 1, 0, 7, 1, 7, 7, 2, 2, 4, 5, 1, 21, 24, 1, 4, 0, 0, 0, 0, 1, 0, 1, 1,
            11, 1, 2, 0, 0, 0, 8, 0, 3, 0, 0, 0, 3, 1, 20, 2, 4, 1, 4, 2, 0, 1, 1, 2, 0, 2, 0, 1,
            1, 23, 0, 9, 1, 4, 6, 3, 3, 2, 0, 0, 8, 2, 1, 12, 0, 4, 0, 4, 0, 0, 0, 13, 0, 1, 1, 10,
            13, 9, 4, 3, 8, 8, 6, 8, 8, 3, 2, 2, 7, 7, 1, 10, 8, 5, 1, 1, 2, 2, 2, 6, 3, 1, 11, 50,
            1, 5, 1, 0, 2, 0, 1, 1, 27, 1, 0, 1, 1, 0, 0, 1, 14, 10, 0, 4, 2, 2, 0, 0, 0, 5,
        ],
    };
    replay(&game);
}
