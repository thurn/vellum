//! The champion benchmark's corpus: positions from the twelve Legacy test decks, every
//! pairing of them, from Dandân and from four-player Commander, at which the champion (`APP_OPPONENT`) is measured making
//! real decisions.
//!
//! Each pairing of two decks ([`PAIRINGS`]) has one position of each [`Kind`]: a `turn`, where
//! the active player has their first real choice in their precombat main phase and the
//! champion runs its budgeted turn search, and a `reply`, where the player who is not active
//! has their first real choice of that turn and the champion runs PIMC. Dandân and Commander
//! have four of each kind. A position is a turn-start [`Checkpoint`] cut from a game the champion played
//! against itself, with the seed and the kind; `lucca-corpus` plays those games and writes the
//! files under [`corpus_dir`], which are committed and pinned by the test
//! `corpus_never_changes`.
//!
//! A position becomes a decision by [`reach`], the same way in the generator, the benchmarks
//! and the tests: a new game of the position's seed arranged as the checkpoint stood
//! ([`vellum_save::checkpoint::start`]), played on by the rollout policy under the smart
//! stops to the first decision of the position's kind with at least two candidates.
//!
//! [`decide`] holds what the benchmarks measure: a fresh champion making each reached
//! decision at [`WORK`] steps with the world counts of [`MINIATURE`], whose comments give the
//! phase shares the settings were chosen by. [`profile`] holds the ungated subjects the
//! decisions are made of: rollouts, the engine and the rollout policy.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use vellum_card_store::{Color, ColorSet, STORE};
use vellum_cards::CARDS;
use vellum_cards::decks::{FORGETFUL_FISH, named};
use vellum_engine::card::Colors;
use vellum_engine::rng::SplitMix64;
use vellum_engine::{
    Decision, DecisionKind, Format, GameTable, Large, Layout, Observation, Outcome, Replay,
    Scratch, Seat, Small, StallReason, State, Step, TurnStep, apply, next,
};
use vellum_save::checkpoint::{Checkpoint, start};
use vellum_search::{ROLLOUT_TEMPERATURE, RolloutPolicy, Softmax};

pub mod decide;
// The corpus generator, which plays whole games with the search. No count uses it, so a count
// benchmark's build (`cargo_count_bench` in `tools/src/vellum_tools/bench.py`) leaves it out.
#[cfg(not(deck_cards))]
pub mod generate;
pub mod profile;

pub use decide::{
    MINIATURE, Measured, WORK, Workload, champion, decide, measure_set, reference_threads,
    steps_line,
};

/// The decks the pairings are made of, by the keys a start request names them with
/// ([`vellum_cards::decks::named`]).
pub const DECKS: [&str; 12] = [
    "dimir-hogaak",
    "legacy-omni-aluren",
    "legacy-jeskai-control",
    "legacy-deadguy-ale",
    "legacy-eldrazi-aggro",
    "legacy-lands",
    "legacy-badgermole-elves",
    "legacy-doomsday",
    "legacy-beseech-storm",
    "legacy-cephalid-breakfast",
    "legacy-mystic-forge",
    "legacy-goblin-welder",
];

/// The shared-deck format's deck, by its key.
pub const DANDAN: &str = "forgetful-fish";

/// Every unordered pair of [`DECKS`] by index, `(i, j)` with `i <= j`, in lexicographic order:
/// the mirrors and every two different decks.
pub const PAIRINGS: [(usize, usize); DECKS.len() * (DECKS.len() + 1) / 2] = pairings();

const fn pairings() -> [(usize, usize); DECKS.len() * (DECKS.len() + 1) / 2] {
    let mut out = [(0, 0); DECKS.len() * (DECKS.len() + 1) / 2];
    let (mut i, mut k) = (0, 0);
    while i < DECKS.len() {
        let mut j = i;
        while j < DECKS.len() {
            out[k] = (i, j);
            k += 1;
            j += 1;
        }
        i += 1;
    }
    out
}

/// The Dandân games the generator plays, each giving one position of each kind.
pub const DANDAN_GAMES: u64 = 4;

/// What the files say they are.
pub const FIXTURE: &str = "lucca-champion-decisions/v2";

/// The first turn a position may be cut at: by then each deck has lands and spells out.
pub const FIRST_TURN: u16 = 4;

/// The four Commander decks of the four-player Commander group, in the seat order of its first
/// game ([`commander_table`]).
pub const COMMANDERS: [&str; 4] = [
    "commander-adeline",
    "commander-urza",
    "commander-reki",
    "commander-griselbrand",
];

/// Commander games the corpus is cut from, two positions each.
pub const COMMANDER_GAMES: u64 = 4;

/// [`FIRST_TURN`] for Commander. Each player's turn has its own number, so this is the first
/// turn of the second round.
pub const COMMANDER_FIRST_TURN: u16 = 5;

/// One file of the corpus, and the games it is cut from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Job {
    /// Pairing `p` of [`PAIRINGS`].
    Pairing(usize),
    Dandan,
    /// Four-player Commander.
    Commander,
}

impl Job {
    /// Every file: the pairings in [`PAIRINGS`] order, then Dandân and Commander.
    pub fn all() -> Vec<Job> {
        (0..PAIRINGS.len())
            .map(Job::Pairing)
            .chain([Job::Dandan, Job::Commander])
            .collect()
    }

    pub fn pairing(self) -> Option<usize> {
        match self {
            Job::Pairing(p) => Some(p),
            Job::Dandan | Job::Commander => None,
        }
    }

    /// The deck keys the file names: a pairing's two in [`PAIRINGS`] order, Dandân's one, or
    /// [`COMMANDERS`].
    pub fn decks(self) -> Vec<&'static str> {
        match self {
            Job::Pairing(p) => vec![DECKS[PAIRINGS[p].0], DECKS[PAIRINGS[p].1]],
            Job::Dandan => vec![DANDAN],
            Job::Commander => COMMANDERS.to_vec(),
        }
    }

    /// The tables the file's positions are played on: one, or for Commander one a game, since
    /// the decks change seats between games.
    pub fn tables(self) -> Vec<GameTable> {
        match self {
            Job::Pairing(p) => vec![table(p)],
            Job::Dandan => vec![dandan_table()],
            Job::Commander => (0..COMMANDER_GAMES).map(commander_table).collect(),
        }
    }
}

/// Which decision of its turn a position stops at.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// The active player's first priority in their precombat main phase with an empty stack.
    Turn,
    /// The first decision of the player who is not active: a response, a block or a priority
    /// at the end of the turn.
    Reply,
}

impl Kind {
    pub const BOTH: [Kind; 2] = [Kind::Turn, Kind::Reply];

    /// Whether `d`, asked in `s`, is a decision of this kind, given it has two candidates.
    fn matches<L: Layout>(self, s: &State<L>, d: &Decision<L>) -> bool {
        let active = s.turn().active();
        match self {
            Kind::Turn => {
                d.kind == DecisionKind::Priority
                    && d.decider == active
                    && s.turn().step() == TurnStep::PrecombatMain
                    && s.stack().is_empty()
            }
            Kind::Reply => d.decider != active,
        }
    }
}

/// One position: the board as a turn began in a game of `seed`, and the kind of decision of
/// that turn it stops at.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Position {
    pub seed: u64,
    pub turn: u16,
    pub kind: Kind,
    pub board: Checkpoint,
}

/// A file of the corpus: a pairing's positions, Dandân's or Commander's.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct File {
    pub fixture: String,
    /// The deck keys ([`Job::decks`]).
    pub decks: Vec<String>,
    pub positions: Vec<Position>,
}

/// The decision a position stops at, in the layout it was reached in.
pub struct Reached<L: Layout = Small> {
    pub state: State<L>,
    pub decision: Decision<L>,
    /// Who decides.
    pub seat: Seat,
}

/// A reached decision in [`Small`], or in [`Large`] where the game outgrew `Small`, as the
/// app's `Widening` agent goes on in it.
pub enum Reach {
    Small(Box<Reached<Small>>),
    Large(Box<Reached<Large>>),
}

impl Reach {
    pub fn seat(&self) -> Seat {
        match self {
            Reach::Small(r) => r.seat,
            Reach::Large(r) => r.seat,
        }
    }

    /// How many candidates the decision has.
    pub fn candidates(&self) -> usize {
        match self {
            Reach::Small(r) => r.decision.len(),
            Reach::Large(r) => r.decision.len(),
        }
    }

    /// The reached state's position hash, the same in either layout.
    pub fn canonical_hash(&self) -> u64 {
        match self {
            Reach::Small(r) => r.state.canonical_hash(),
            Reach::Large(r) => r.state.canonical_hash(),
        }
    }

    /// How many players are still in the game at the decision.
    pub fn players_in_game(&self) -> u32 {
        match self {
            Reach::Small(r) => r.state.players().count(),
            Reach::Large(r) => r.state.players().count(),
        }
    }
}

/// The file name of pairing `p`: the two deck keys in [`PAIRINGS`] order.
pub fn file_name(p: usize) -> String {
    let (i, j) = PAIRINGS[p];
    format!("{}--{}.json", DECKS[i], DECKS[j])
}

/// The seat deck `i` of pairing `p` plays in, which is the active seat of both of its
/// positions: the first seat when `p` is even and the second when it is odd. In a mirror, the
/// first seat, so that the turn's decider is the first seat and the reply's the second.
pub fn first_deck_seat(p: usize) -> Seat {
    let (i, j) = PAIRINGS[p];
    if i == j || p.is_multiple_of(2) {
        Seat::P0
    } else {
        Seat::P1
    }
}

/// The table of pairing `p`, as the app builds a game of those two decks: each seat's main
/// deck and sideboard, deck `i` in [`first_deck_seat`].
///
/// # Panics
///
/// When a deck of [`DECKS`] is unknown or does not build, which the tests rule out.
pub fn table(p: usize) -> GameTable {
    let (i, j) = PAIRINGS[p];
    let deck = |k: usize| named(DECKS[k]).expect("a deck of DECKS");
    let mut seated = [deck(i), deck(j)];
    if first_deck_seat(p) == Seat::P1 {
        seated.swap(0, 1);
    }
    GameTable::with_sideboards(
        Format::constructed(),
        &CARDS,
        seated.map(|d| d.list),
        seated.map(|d| d.sideboard),
    )
    .unwrap_or_else(|e| panic!("pairing {}: {e:?}", file_name(p)))
}

/// The Dandân table: one shared library, so the second seat's list is empty.
///
/// # Panics
///
/// When the Dandân deck does not build.
pub fn dandan_table() -> GameTable {
    GameTable::new(Format::shared_deck(), &CARDS, [FORGETFUL_FISH, &[]]).expect("the Dandân deck")
}

/// The table of Commander game `game`: four seats, seat `s` playing deck `s + game` of
/// [`COMMANDERS`], so that over the four games each deck plays from each seat. Its state is
/// [`Large`], since four decks of 100 cards outgrow [`Small`].
///
/// # Panics
///
/// When a deck of [`COMMANDERS`] is unknown or does not build.
pub fn commander_table(game: u64) -> GameTable {
    let shift = usize::try_from(game % 4).expect("a seat fits usize");
    let mut keys = COMMANDERS;
    keys.rotate_left(shift);
    let decks = keys.map(|key| named(key).expect("a Commander deck"));
    let lists = decks.map(|d| d.list);
    let leaders: Vec<Vec<(u8, &str)>> = decks
        .iter()
        .map(|d| d.commanders.iter().map(|&name| (1, name)).collect())
        .collect();
    let leaders: Vec<&[(u8, &str)]> = leaders.iter().map(Vec::as_slice).collect();
    let identities = decks.map(|d| {
        d.commanders
            .iter()
            .fold(Colors::NONE, |all, name| all.union(color_identity(name)))
    });
    GameTable::with_commanders(Format::commander(), &CARDS, &lists, &leaders, &identities)
        .unwrap_or_else(|e| panic!("Commander game {game}: {e:?}"))
}

/// The color identity the card store gives the card `name` (see CR 903.4), as the app's
/// session reads it.
fn color_identity(name: &str) -> Colors {
    let identity: ColorSet = STORE.card(name).expect("a stored card").color_identity();
    Color::ALL
        .into_iter()
        .zip(Colors::EACH)
        .filter(|&(color, _)| identity.contains(color))
        .fold(Colors::NONE, |all, (_, colors)| all.union(colors))
}

/// Where the corpus is committed: this crate's `corpus/`.
pub fn corpus_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("corpus")
}

/// A corpus file's path under a corpus directory: `lucca/<a>--<b>.json` for a pairing,
/// `dandan.json` or `commander.json`.
pub fn path(dir: &Path, job: Job) -> PathBuf {
    match job {
        Job::Pairing(p) => dir.join("lucca").join(file_name(p)),
        Job::Dandan => dir.join("dandan.json"),
        Job::Commander => dir.join("commander.json"),
    }
}

/// A file's text as the generator writes it: pretty JSON with a final newline.
///
/// # Errors
///
/// When serialization fails.
pub fn to_text(file: &File) -> Result<String, String> {
    Ok(serde_json::to_string_pretty(file).map_err(|e| e.to_string())? + "\n")
}

/// The positions of one file with the tables they are played on.
pub struct Set {
    pub job: Job,
    /// [`Job::tables`].
    pub tables: Vec<GameTable>,
    pub file: File,
}

impl Set {
    /// The table position `k` of the file is played on.
    pub fn table(&self, k: usize) -> &GameTable {
        // A file of several tables holds the positions of one game after another's.
        let game = if self.tables.len() == 1 {
            0
        } else {
            k / Kind::BOTH.len()
        };
        &self.tables[game]
    }
}

/// The corpus in `dir`, in [`Job::all`] order.
///
/// # Errors
///
/// When a file is missing, unreadable, or names other decks than its place says.
pub fn load(dir: &Path) -> Result<Vec<Set>, String> {
    Job::all()
        .into_iter()
        .map(|job| load_one(dir, job))
        .collect()
}

/// One file of the corpus in `dir`.
///
/// # Errors
///
/// As [`load`].
pub fn load_one(dir: &Path, job: Job) -> Result<Set, String> {
    let path = path(dir, job);
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let file: File = serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
    let decks = job.decks();
    if file.fixture != FIXTURE || file.decks != decks {
        return Err(format!(
            "{}: not a {FIXTURE} file of {decks:?}",
            path.display()
        ));
    }
    Ok(Set {
        job,
        tables: job.tables(),
        file,
    })
}

/// The decision `position` stops at in a game on `t` ([`find`]).
///
/// # Errors
///
/// When the board does not fit the table, or the turn has no decision of the position's kind.
pub fn reach(t: &GameTable, position: &Position) -> Result<Reach, String> {
    find(t, position)?.ok_or_else(|| {
        format!(
            "turn {} of seed {:#x} has no {:?} decision",
            position.turn, position.seed, position.kind
        )
    })
}

/// The first decision of `position`'s kind with at least two candidates in its turn: a new
/// game of its seed arranged as its board stood, played on with the rollout policy's softmax
/// rollouts, seeded by the seed, under the smart stops. Played in [`Small`], or from the start
/// in [`Large`] when the board or the game outgrows `Small`, which plays the same game since
/// a card's place does not depend on the layout. None when the turn or the game ends first.
///
/// # Errors
///
/// When the board does not fit the table in either layout.
pub fn find(t: &GameTable, position: &Position) -> Result<Option<Reach>, String> {
    let policy = RolloutPolicy::new(t);
    if let Ok(s) = start::<Small>(t, &position.board, position.seed)
        && let Some(found) = play_to(t, &policy, s, position)
    {
        return Ok(found.map(|r| Reach::Small(Box::new(r))));
    }
    let s = start::<Large>(t, &position.board, position.seed)?;
    Ok(play_to(t, &policy, s, position)
        .unwrap_or_else(|| panic!("seed {:#x}: Large ran out of a capacity", position.seed))
        .map(|r| Reach::Large(Box::new(r))))
}

/// Plays `s` on to `position`'s decision. The outer None when the layout runs out of a
/// capacity, the inner when the turn or the game ends first.
#[allow(clippy::large_types_passed_by_value)] // The state the game is played on.
#[allow(clippy::option_option)] // Out of capacity, and not found, are different answers.
fn play_to<L: Layout>(
    t: &GameTable,
    policy: &RolloutPolicy,
    mut s: State<L>,
    position: &Position,
) -> Option<Option<Reached<L>>> {
    let mut rng = SplitMix64::new(position.seed);
    let mut x = Scratch::<L>::new();
    let out_of_room = |s: &State<L>| s.outcome() == Some(Outcome::Stalled(StallReason::Capacity));
    loop {
        let step = next(&mut s, t, &mut x, &mut Replay);
        if out_of_room(&s) {
            return None;
        }
        let Step::Decide(d) = step else {
            return Some(None);
        };
        if s.turn().number() > position.turn {
            return Some(None);
        }
        if d.len() >= 2 && position.kind.matches(&s, &d) {
            return Some(Some(Reached {
                state: s,
                seat: d.decider,
                decision: d,
            }));
        }
        let mut soft = Softmax {
            rng: &mut rng,
            temperature: ROLLOUT_TEMPERATURE,
        };
        let c = policy.choose_soft(t, Observation::new(&s, d.decider), &d, &mut soft);
        apply(&mut s, t, &mut x, &mut Replay, c);
        if out_of_room(&s) {
            return None;
        }
    }
}

#[cfg(test)]
mod tests;
