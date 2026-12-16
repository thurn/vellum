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
    /// (`Format::SHARED_DECK`).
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
            Format::SHARED_DECK
        } else {
            Format::CONSTRUCTED
        };
        let table =
            GameTable::new(format, &CARDS, [decks[0].as_slice(), decks[1].as_slice()]).unwrap();
        let state = State::new(&table, self.seed, Profile::SMART).unwrap();
        let random = vellum_search::agent("random").unwrap();
        let stand_in = (random.new)(&table, self.seed, vellum_search::Budget::DEFAULT);
        Game::prepared(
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
        )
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
            let n = case.get() + 1;
            case.set(n);
            if n == 1 || n.is_multiple_of(16) || n == cases {
                emit(format!(
                    "session fuzz {test} generator {first} case {n}/{cases} seed {}",
                    game.seed
                ));
            }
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
            emit(format!("session fuzz {test} passed {cases} cases"));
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
