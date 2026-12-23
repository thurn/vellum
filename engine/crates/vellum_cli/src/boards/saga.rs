//! Boards with Summon: Shiva, a Saga that is a creature, and her chapters on the stack. The human
//! holds an instant that can counter abilities, so that each chapter waits for them.

use vellum_card_names::names::{
    BOND_BEETLE, FABLE_OF_THE_MIRROR_BREAKER, FOREST, GRIZZLY_BEARS, SNAPCASTER_MAGE, STIFLE,
    SUMMON_PRIMAL_ODIN, SUMMON_SHIVA, SWAMP, YAWGMOTH_THRAN_PHYSICIAN,
};
use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep};
use vellum_scenario::{Action, P0, P1, Permanent, Pick, Scenario};

use super::shorthand::{ISLAND_, LANDS, PLAINS_, choose};

/// Yawgmoth's third ability, which proliferates.
const PROLIFERATE: u8 = 2;

/// The opponent casts Summon: Shiva, whose first chapter targets the human's Snapcaster Mage.
const CHAPTER: Scenario = Scenario::new("saga-creature")
    .at(4, P1, TurnStep::PrecombatMain)
    .permanents(
        P0,
        &[
            Permanent::new(SNAPCASTER_MAGE),
            Permanent::new(GRIZZLY_BEARS),
            ISLAND_,
        ],
    )
    .hand(P0, &[STIFLE])
    .library(P0, LANDS)
    .permanents(P1, &[ISLAND_; 5])
    .hand(P1, &[SUMMON_SHIVA])
    .library(P1, LANDS)
    .actions(&[
        Action::cast(P1, SUMMON_SHIVA),
        Action::Resolve,
        choose(P1, DecisionKind::Target, SNAPCASTER_MAGE),
    ]);

/// The opponent attacks with a Summon: Shiva that has two lore counters and the +1/+1 counter of
/// Bond Beetle. The human has three tapped Summon: Primal Odins alike.
const ATTACK: Scenario = Scenario::new("saga-creature-attack")
    .at(4, P1, TurnStep::PrecombatMain)
    .permanents(
        P0,
        &[ODIN, ODIN, ODIN, Permanent::new(GRIZZLY_BEARS), ISLAND_],
    )
    .library(P0, LANDS)
    .permanents(P1, &[WAITING, Permanent::new(FOREST), ISLAND_])
    .hand(P1, &[BOND_BEETLE])
    .library(P1, LANDS)
    .actions(&[
        Action::cast(P1, BOND_BEETLE),
        Action::Resolve,
        choose(P1, DecisionKind::Target, SUMMON_SHIVA),
        Action::Resolve,
        choose(P1, DecisionKind::Attacker, SUMMON_SHIVA),
    ]);

/// Summon: Shiva between her second and third chapters.
const WAITING: Permanent = Permanent::new(SUMMON_SHIVA).counters(CounterKind::Lore, 2);

const ODIN: Permanent = Permanent::new(SUMMON_PRIMAL_ODIN)
    .counters(CounterKind::Lore, 2)
    .tapped();

/// With Summon: Shiva's first chapter on the stack, the opponent proliferates her lore counter, so
/// that her second chapter goes on the stack above it. Fable of the Mirror-Breaker stands beside
/// her.
const TWO: Scenario = Scenario::new("saga-creature-two-chapters")
    .at(4, P1, TurnStep::PrecombatMain)
    .permanents(
        P0,
        &[
            Permanent::new(SNAPCASTER_MAGE),
            Permanent::new(GRIZZLY_BEARS),
            ISLAND_,
        ],
    )
    .hand(P0, &[STIFLE])
    .library(P0, LANDS)
    .permanents(
        P1,
        &[
            Permanent::new(FABLE_OF_THE_MIRROR_BREAKER).counters(CounterKind::Lore, 1),
            Permanent::new(YAWGMOTH_THRAN_PHYSICIAN),
            ISLAND_,
            ISLAND_,
            ISLAND_,
            ISLAND_,
            PLAINS_,
            Permanent::new(SWAMP),
            Permanent::new(SWAMP),
        ],
    )
    .hand(P1, &[SUMMON_SHIVA, GRIZZLY_BEARS])
    .library(P1, LANDS)
    .actions(&[
        Action::cast(P1, SUMMON_SHIVA),
        Action::Resolve,
        choose(P1, DecisionKind::Target, SNAPCASTER_MAGE),
        Action::activate(P1, YAWGMOTH_THRAN_PHYSICIAN, PROLIFERATE),
        choose(P1, DecisionKind::ChooseUpTo, SUMMON_SHIVA),
        Action::answer(P1, DecisionKind::ChooseUpTo, Pick::Done),
        choose(P1, DecisionKind::Target, GRIZZLY_BEARS),
    ]);

pub(super) const SAGA: &[Scenario] = &[CHAPTER, ATTACK, TWO];
