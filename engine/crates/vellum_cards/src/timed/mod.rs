//! Plays one test of the neutral timed-test format (the types below, written by
//! `tools/src/vellum_tools/xmage_test_format.py`) through [`vellum_scenario::Live`] and
//! reports whether Vellum's results agree with the test's checks.
//!
//! The result of a test is an ordinary list of scenario [`Action`]s, so the scenario printed for
//! it replays with [`vellum_scenario::run`]. [`setup`] builds the starting position,
//! [`priority`] chooses what to do when a player has priority, [`answers`] answers every other
//! decision, and [`checks`] turns each check into assertions. A decision with several different
//! candidates and no answer in the test ends the run: the player never invents one.
//! [`payments`] tries other ways to pay when a run disagrees, and [`needed`] finds the cards a
//! test that agrees depends on.

mod answers;
mod checks;
mod needed;
mod payments;
mod priority;
mod setup;

#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet};
use std::panic::{AssertUnwindSafe, catch_unwind};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use vellum_card::TurnStep;
use vellum_engine::{CardTable, Large, Layout, Seat, Small};

/// A player, by the test's name for them.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub enum SeatName {
    A,
    B,
    C,
    D,
}

impl SeatName {
    fn seat(self) -> Seat {
        match self {
            SeatName::A => Seat::P0,
            SeatName::B => Seat::P1,
            SeatName::C => Seat::P2,
            SeatName::D => Seat::P3,
        }
    }
}

/// A target or defender: a card by name, or a player.
#[derive(Clone, Debug, Deserialize)]
#[serde(untagged)]
pub enum Target {
    Player { player: SeatName },
    Name(String),
}

/// One answer in a player's queue.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(untagged)]
pub enum Single {
    Flag(bool),
    Text(String),
    Skip {
        skip: bool,
    },
    Amount {
        amount: u64,
    },
    X {
        x: u64,
    },
    #[serde(skip_serializing)]
    Player {
        player: SeatName,
    },
}

/// One entry of a queue: a single answer, or the list `XMage` splits at `^`.
#[derive(Clone, Debug, Deserialize)]
#[serde(untagged)]
pub enum Answer {
    Many(Vec<Single>),
    One(Single),
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Queues {
    choices: Vec<Answer>,
    targets: Vec<Answer>,
    modes: Vec<Answer>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Setup {
    player: SeatName,
    zone: String,
    card: String,
    count: u16,
    tapped: bool,
}

#[derive(Clone, Copy, Debug, Deserialize)]
pub struct Time {
    turn: u16,
    #[serde(deserialize_with = "step")]
    step: TurnStep,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Verb {
    PlayLand,
    Cast,
    Activate,
    Mana,
    Wait,
    Concede,
}

#[derive(Clone, Debug, Deserialize)]
pub struct TimedAction {
    player: SeatName,
    turn: u16,
    #[serde(deserialize_with = "step")]
    step: TurnStep,
    #[serde(rename = "do")]
    verb: Verb,
    card: Option<String>,
    ability: Option<String>,
    #[serde(default)]
    targets: Vec<Target>,
    on_stack: Option<String>,
    count: Option<usize>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Attack {
    player: SeatName,
    turn: u16,
    card: String,
    defender: Option<Target>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Block {
    player: SeatName,
    turn: u16,
    card: String,
    attacker: String,
}

#[derive(Clone, Debug, Deserialize)]
#[allow(clippy::struct_field_names, reason = "the format names the field")]
pub struct Check {
    at: Option<Time>,
    /// How many of the record's actions come before a timed check in the test's source.
    after: Option<usize>,
    check: String,
    player: Option<SeatName>,
    card: Option<String>,
    ability: Option<String>,
    counter: Option<String>,
    value: Option<Value>,
    #[serde(default)]
    not: bool,
}

/// One test, as the parser writes it.
#[derive(Clone, Debug, Deserialize)]
pub struct Record {
    pub id: String,
    seats: u8,
    /// A Commander game (CR 903), whose command zones hold commanders.
    #[serde(default)]
    commander: bool,
    #[serde(default)]
    life: BTreeMap<SeatName, i16>,
    /// The players whose library holds only the test's own cards.
    #[serde(default)]
    keep_library: BTreeSet<SeatName>,
    #[serde(default)]
    setup: Vec<Setup>,
    #[serde(default)]
    actions: Vec<TimedAction>,
    #[serde(default)]
    attacks: Vec<Attack>,
    #[serde(default)]
    blocks: Vec<Block>,
    #[serde(default)]
    answers: BTreeMap<SeatName, Queues>,
    stop: Option<Time>,
    #[serde(default)]
    checks: Vec<Check>,
    #[serde(default)]
    unsupported: Vec<String>,
}

fn step<'de, D: serde::Deserializer<'de>>(de: D) -> Result<TurnStep, D::Error> {
    use TurnStep as S;
    let name = String::deserialize(de)?;
    [
        S::Untap,
        S::Upkeep,
        S::Draw,
        S::PrecombatMain,
        S::BeginningOfCombat,
        S::DeclareAttackers,
        S::DeclareBlockers,
        S::FirstStrikeDamage,
        S::CombatDamage,
        S::EndOfCombat,
        S::PostcombatMain,
        S::End,
        S::Cleanup,
    ]
    .into_iter()
    .find(|s| format!("{s:?}") == name)
    .ok_or_else(|| serde::de::Error::custom(format!("no step named {name}")))
}

/// How a test went.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    Agrees,
    Disagrees,
    Unanswered,
    UnmatchedAbility,
    Leftover,
    Unplayable,
    Panicked,
}

/// A check that did not hold.
#[derive(Clone, Debug, Serialize)]
pub struct Failed {
    /// The check's index in the record's `checks`.
    pub check: usize,
    pub kind: String,
    pub expected: Value,
    /// What Vellum had instead.
    pub found: String,
}

/// What [`play`] says about one test.
#[derive(Clone, Debug, Serialize)]
pub struct Report {
    pub id: String,
    pub outcome: Outcome,
    /// Why the run was `unanswered`, `unmatched_ability`, `unplayable` or `panicked`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub failed: Vec<Failed>,
    /// The indices in `actions` of those never done.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub skipped: Vec<usize>,
    /// The indices in `checks` of those never run.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub skipped_checks: Vec<usize>,
    /// Answers, targets, attacks and blocks the game never asked for.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub unused: Vec<String>,
    /// The run as a scenario, for every test that started.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// The test agrees only with another way to pay than the first.
    pub payment_dependent: bool,
    /// For a test that agrees, the cards with rules text it fails without.
    pub load_bearing: Vec<&'static str>,
    /// Some two of `load_bearing` are in no hand-written scenario together.
    pub new_pair: bool,
    /// How many candidates the first payment with several had, or 0.
    #[serde(skip)]
    plans: usize,
    /// The engine gave up on the game.
    #[serde(skip)]
    stalled: bool,
}

impl Report {
    fn new(id: String, outcome: Outcome, reason: Option<String>) -> Report {
        Report {
            id,
            outcome,
            reason,
            failed: Vec::new(),
            skipped: Vec::new(),
            skipped_checks: Vec::new(),
            unused: Vec::new(),
            source: None,
            payment_dependent: false,
            load_bearing: Vec::new(),
            new_pair: false,
            plans: 0,
            stalled: false,
        }
    }
}

/// Why a run ended early.
enum Stop {
    Unanswered(String),
    Unmatched(String),
    Unplayable(String),
}

impl Stop {
    fn report(self) -> (Outcome, String) {
        match self {
            Stop::Unanswered(why) => (Outcome::Unanswered, why),
            Stop::Unmatched(why) => (Outcome::UnmatchedAbility, why),
            Stop::Unplayable(why) => (Outcome::Unplayable, why),
        }
    }
}

/// Plays `record` with the cards of `cards`. A panic in the engine is reported, not raised.
pub fn play(cards: &'static CardTable, record: &Record) -> Report {
    let mut report = payments::play(cards, record);
    if report.outcome == Outcome::Agrees {
        needed::report(cards, record, &mut report);
    }
    report
}

/// One run of `record`, taking the candidate `plan` of the first payment with several. A
/// game of commanders or of more than two players needs the `Large` layout.
fn run(cards: &'static CardTable, record: &Record, plan: usize) -> Report {
    if record.commander || record.seats > 2 {
        run_in::<Large>(cards, record, plan)
    } else {
        let small = run_in::<Small>(cards, record, plan);
        // What `Small` cannot hold, such as the life paid to activate an ability, ends its game.
        if small.stalled {
            run_in::<Large>(cards, record, plan)
        } else {
            small
        }
    }
}

fn run_in<L: Layout>(cards: &'static CardTable, record: &Record, plan: usize) -> Report {
    let unplayable = |why: String| Report::new(record.id.clone(), Outcome::Unplayable, Some(why));
    if !record.unsupported.is_empty() {
        return unplayable(format!("unsupported: {}", record.unsupported.join(", ")));
    }
    let played = catch_unwind(AssertUnwindSafe(|| {
        priority::Game::<L>::deal(cards, record).map(|mut game| {
            game.answers.plan = plan;
            game.finish()
        })
    }));
    match played {
        Ok(Ok(report)) => report,
        Ok(Err(why)) => unplayable(why),
        Err(panic) => {
            let why = (panic.downcast_ref::<&str>().map(ToString::to_string))
                .or_else(|| panic.downcast_ref::<String>().cloned());
            Report::new(record.id.clone(), Outcome::Panicked, why)
        }
    }
}
