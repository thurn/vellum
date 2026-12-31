//! Playing the champion's games the corpus is cut from, for the `lucca-corpus` example.
//!
//! Each pairing plays one game of seed [`seed`], the champion (`APP_OPPONENT` at
//! [`WORK`] engine steps a decision, on one thread, wrapped in `Widening` as the app's
//! `deep_family` wraps it) in every seat of the table. Dandân and Commander play four games.
//! As each turn of the cut seat begins, from [`FIRST_TURN`] on ([`COMMANDER_FIRST_TURN`] in
//! Commander), the board is cut ([`Checkpoint::of`]); a cut whose checkpoint is clean and
//! whose turn [`reach`]es a decision of a kind still missing, with every player still in the
//! game, becomes that kind's position. A pairing's cut seat is deck `i`'s. Dandân's alternates
//! between the two seats. Commander's alternates between the first and third seats, which
//! makes each of the four decks the active one in one game.
//! A game that ends without both kinds is followed by the next seed's (`^ 1`, `^ 2`, ...), up
//! to [`TRIES`] games, after which the pairing fails.

use std::thread;
use std::time::Instant;

use vellum_engine::rng::SplitMix64;
use vellum_engine::{
    Choice, GameTable, Large, Layout, Outcome, Profile, Replay, Scratch, Seat, Small, StallReason,
    State, Step, StepPosition, apply, next_in_step, observe,
};
use vellum_save::checkpoint::{Checkpoint, clean};
use vellum_search::{APP_OPPONENT, Agent, AgentDecision, LongSearch, Settings, Widening};

pub use super::Job;
use super::{
    COMMANDER_FIRST_TURN, COMMANDER_GAMES, DANDAN_GAMES, FIRST_TURN, FIXTURE, File, Kind, Position,
    find, first_deck_seat,
};

/// The stack of a thread that searches: the search recurses deeply on some positions, as
/// `vellum_cli`'s workers say. The reservation costs no memory until it is used.
pub const STACK: usize = 256 << 20;

/// The champion's engine steps a decision in the two-player games.
pub const WORK: u64 = 1_000_000;

/// The champion's engine steps a decision in the Commander games: at [`WORK`] a decision of
/// four players takes 13 seconds, and a game of hundreds of decisions takes hours. It changes
/// only which boards the games reach, not what is measured at them.
pub const COMMANDER_WORK: u64 = 100_000;

/// Games a pairing may play to find a position of each kind.
pub const TRIES: u64 = 8;

/// The last turn a game is played to: past it, the game gives no position.
const LAST_TURN: u16 = 30;

/// The first game seed of pairing `p`, or of Dandân or Commander game `p`; try `k` plays `seed(p) ^ k`.
pub fn seed(p: u64) -> u64 {
    0x00C0_FFEE ^ (p << 8)
}

/// The seeds of a game's agents, each seat's from its own stream, as `vellum_cli` seeds
/// its games' agents.
fn seat_seeds(seed: u64, seats: u8) -> Vec<u64> {
    let mut rng = SplitMix64::new(seed ^ 0xa9e1_7c3b_55d0_e4f1);
    (0..seats).map(|_| rng.next_u64()).collect()
}

/// Games a job plays, one or more seeds each.
fn games(job: Job) -> u64 {
    match job {
        Job::Pairing(_) => 1,
        Job::Dandan => DANDAN_GAMES,
        Job::Commander => COMMANDER_GAMES,
    }
}

/// The seed of game `g` of a job, and the seat whose turns it is cut at.
fn game(job: Job, g: u64) -> (u64, Seat) {
    match job {
        Job::Pairing(p) => (seed(p as u64), first_deck_seat(p)),
        Job::Dandan => (seed(g), if g % 2 == 0 { Seat::P0 } else { Seat::P1 }),
        Job::Commander => (seed(g), if g % 2 == 0 { Seat::P0 } else { Seat::P2 }),
    }
}

/// The position of each kind from game `g` of `job`, played on `t`.
fn positions_of(
    t: &GameTable,
    job: Job,
    g: u64,
    first_turn: u16,
    decks: &[String],
) -> Result<Vec<Position>, String> {
    let (base, seat) = game(job, g);
    let mut found: [Option<Position>; 2] = [None, None];
    for k in 0..TRIES {
        let work = match job {
            Job::Commander => COMMANDER_WORK,
            Job::Pairing(_) | Job::Dandan => WORK,
        };
        cut(t, base ^ k, seat, (first_turn, work), &mut found)
            .map_err(|e| format!("{}, game {:#x}: {e}", decks.join(" vs "), base ^ k))?;
        if found.iter().all(Option::is_some) {
            break;
        }
    }
    Kind::BOTH
        .into_iter()
        .zip(found)
        .map(|(kind, position)| {
            position.ok_or_else(|| {
                format!(
                    "{}: no {kind:?} position in {TRIES} games from seed {base:#x}",
                    decks.join(" vs ")
                )
            })
        })
        .collect()
}

/// Plays a job's games and builds its file.
///
/// # Errors
///
/// When a game yields no position of a kind within [`TRIES`] seeds, naming the job, or a
/// board does not fit its table.
pub fn file(job: Job) -> Result<File, String> {
    let tables = job.tables();
    let decks: Vec<String> = job.decks().into_iter().map(str::to_owned).collect();
    let first_turn = match job {
        Job::Commander => COMMANDER_FIRST_TURN,
        Job::Pairing(_) | Job::Dandan => FIRST_TURN,
    };
    // A file's games play at the same time, since one of a large table takes many minutes.
    let games: Vec<Result<Vec<Position>, String>> = thread::scope(|scope| {
        let playing: Vec<_> = (0..games(job))
            .map(|g| {
                let t = match tables.as_slice() {
                    [one] => one,
                    many => &many[usize::try_from(g).expect("a game number fits usize")],
                };
                let decks = &decks;
                thread::Builder::new()
                    .stack_size(STACK)
                    .spawn_scoped(scope, move || positions_of(t, job, g, first_turn, decks))
                    .expect("a thread with a large stack starts")
            })
            .collect();
        playing
            .into_iter()
            .map(|game| game.join().unwrap_or_else(|p| std::panic::resume_unwind(p)))
            .collect()
    });
    let mut positions = Vec::new();
    for game in games {
        positions.extend(game?);
    }
    Ok(File {
        fixture: FIXTURE.to_owned(),
        decks,
        positions,
    })
}

/// The engine call a game makes next.
#[derive(Clone, Copy)]
enum Call {
    /// Advance within the step at the position.
    Next(StepPosition),
    /// Apply a choice made within the step at the position.
    Apply(Choice, StepPosition),
}

/// How a layout's part of a game ended.
enum Left<L: Layout> {
    /// The game is over, or past what it is played for.
    Done,
    /// A call ran out of a capacity: the state before it, and the call to make again.
    Full(Box<State<L>>, Call),
}

/// Plays game `seed` on `t`, filling the kinds still missing in `found` with cuts at the
/// turns `seat` begins.
fn cut(
    t: &GameTable,
    seed: u64,
    seat: Seat,
    (first_turn, work): (u16, u64),
    found: &mut [Option<Position>; 2],
) -> Result<(), String> {
    let settings = Settings {
        family: APP_OPPONENT,
        work,
        threads: 1,
        miniature: None,
    };
    let mut agents: Vec<_> = seat_seeds(seed, t.seats())
        .into_iter()
        .map(|s| Widening::new(LongSearch::<Small>::new(t, settings, s)))
        .collect();
    let mut asked = vec![AgentDecision(0); agents.len()];
    // Named as it starts, since the generator's profile aborts on a panic without saying
    // which game it was in.
    eprintln!("game {seed:#x} starts");
    let mut cutter = Cutter {
        t,
        seed,
        seat,
        first_turn,
        found,
    };
    // A table whose decks outgrow `Small` (a deck of more than 100 cards) is played in `Large` from
    // the start, as the app's session starts it.
    let Ok(s) = State::<Small>::deal(t, seed, Profile::SMART) else {
        let s = State::<Large>::deal(t, seed, Profile::SMART).map_err(|e| e.to_string())?;
        let at = s.step_position();
        return match play(t, s, Call::Next(at), &mut agents, &mut asked, &mut cutter)? {
            Left::Done => Ok(()),
            Left::Full(..) => Err(format!("game {seed:#x} ran out of room in Large")),
        };
    };
    let at = s.step_position();
    match play(t, s, Call::Next(at), &mut agents, &mut asked, &mut cutter)? {
        Left::Done => Ok(()),
        Left::Full(before, call) => {
            match play(
                t,
                before.widen(),
                call,
                &mut agents,
                &mut asked,
                &mut cutter,
            )? {
                Left::Done => Ok(()),
                Left::Full(..) => Err(format!("game {seed:#x} ran out of room in Large")),
            }
        }
    }
}

/// What a game cuts its positions with.
struct Cutter<'a> {
    t: &'a GameTable,
    seed: u64,
    seat: Seat,
    first_turn: u16,
    found: &'a mut [Option<Position>; 2],
}

impl Cutter<'_> {
    /// Cuts `s` as its turn begins. Whether every kind is found.
    fn turn_begins<L: Layout>(&mut self, s: &State<L>) -> Result<bool, String> {
        let turn = s.turn();
        let everyone = u32::from(self.t.seats());
        if turn.number() >= self.first_turn
            && turn.active() == self.seat
            && s.players().count() == everyone
        {
            let board = Checkpoint::of(self.t, s);
            if let Some(lost) = &board.lingering {
                eprintln!(
                    "game {:#x}: turn {} lingers: {lost}",
                    self.seed,
                    turn.number()
                );
            }
            if clean(&board) {
                for (kind, slot) in Kind::BOTH.into_iter().zip(self.found.iter_mut()) {
                    if slot.is_some() {
                        continue;
                    }
                    let position = Position {
                        seed: self.seed,
                        turn: turn.number(),
                        kind,
                        board: board.clone(),
                    };
                    if find(self.t, &position)?.is_some_and(|r| r.players_in_game() == everyone) {
                        eprintln!(
                            "game {:#x}: turn {} gives {kind:?}",
                            self.seed,
                            turn.number()
                        );
                        *slot = Some(position);
                    }
                }
            }
        }
        Ok(self.found.iter().all(Option::is_some))
    }
}

/// Plays `s` in its layout from `call` until the game ends, every kind is found, the game
/// passes [`LAST_TURN`], or a call runs out of a capacity.
#[allow(clippy::large_types_passed_by_value)] // The state the game is played on.
fn play<L: Layout, A: Agent<L>>(
    t: &GameTable,
    mut s: State<L>,
    mut call: Call,
    agents: &mut [A],
    asked: &mut [AgentDecision],
    cutter: &mut Cutter<'_>,
) -> Result<Left<L>, String> {
    let mut x = Scratch::<L>::new();
    let (started, mut decisions) = (Instant::now(), 0_u32);
    loop {
        let before = s.clone();
        let step = match call {
            Call::Next(at) => next_in_step(&mut s, t, &mut x, &mut Replay, at),
            Call::Apply(c, _) => {
                apply(&mut s, t, &mut x, &mut Replay, c);
                None
            }
        };
        if s.outcome() == Some(Outcome::Stalled(StallReason::Capacity)) {
            return Ok(Left::Full(Box::new(before), call));
        }
        call = match (call, step) {
            (Call::Next(at), None) => {
                let turn = s.turn().number();
                // A turn is seen as its upkeep begins, as a save's checkpoint is taken.
                if turn != at.turn && cutter.turn_begins(&s)? || turn > LAST_TURN {
                    return Ok(Left::Done);
                }
                Call::Next(s.step_position())
            }
            (_, Some(Step::Over(_))) => return Ok(Left::Done),
            (Call::Next(at), Some(Step::Decide(d))) => {
                // A game takes many minutes, so say how far it is.
                decisions += 1;
                if decisions.is_multiple_of(10) {
                    eprintln!(
                        "game {:#x}: turn {}, {decisions} decisions, {} s",
                        cutter.seed,
                        s.turn().number(),
                        started.elapsed().as_secs()
                    );
                }
                let i = d.decider.index();
                let c = agents[i].choose(observe(&s, t, &mut x, d.decider), &d, asked[i].take());
                Call::Apply(c, at)
            }
            (Call::Apply(_, at), _) => Call::Next(at),
        };
    }
}
