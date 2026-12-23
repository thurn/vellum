//! Boards with Spacecraft, whose station abilities tap a creature for charge counters.

use vellum_card_names::names::{
    BIRDS_OF_PARADISE, ELITE_SPELLBINDER, GALVANIZING_SAWSHIP, LIGHTNING_BOLT, MOUNTAIN,
    SNAPCASTER_MAGE, WARMAKER_GUNSHIP,
};
use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep};
use vellum_scenario::{Action, P0, P1, Permanent, Scenario};

use super::shorthand::{ISLAND_, LANDS, PLAINS_, choose};

/// Warmaker Gunship with six charge counters, its threshold, so it is a creature.
const REACHED: Permanent = Permanent::new(WARMAKER_GUNSHIP).counters(CounterKind::Charge, 6);

/// Galvanizing Sawship has no charge counters, and the human is asked which creature stations
/// it. Birds of Paradise has power 0, and Warmaker Gunship is a creature itself.
const PICK: Scenario = Scenario::new("station-pick")
    .at(3, P0, TurnStep::PrecombatMain)
    .permanents(
        P0,
        &[
            Permanent::new(GALVANIZING_SAWSHIP),
            REACHED,
            Permanent::new(BIRDS_OF_PARADISE),
            Permanent::new(SNAPCASTER_MAGE),
            Permanent::new(ELITE_SPELLBINDER),
            PLAINS_,
        ],
    )
    .library(P0, LANDS)
    .permanents(P1, &[ISLAND_, PLAINS_])
    .library(P1, LANDS)
    .actions(&[Action::activate(P0, GALVANIZING_SAWSHIP, 0)]);

/// Elite Spellbinder has stationed Galvanizing Sawship, and the ability waits on the stack while
/// the human may answer it with Lightning Bolt.
const STACK: Scenario = Scenario::new("station-stack")
    .at(4, P1, TurnStep::PrecombatMain)
    .permanents(
        P1,
        &[
            Permanent::new(GALVANIZING_SAWSHIP),
            Permanent::new(SNAPCASTER_MAGE),
            Permanent::new(ELITE_SPELLBINDER),
            PLAINS_,
        ],
    )
    .library(P1, LANDS)
    .permanents(P0, &[Permanent::new(MOUNTAIN), PLAINS_])
    .hand(P0, &[LIGHTNING_BOLT])
    .library(P0, LANDS)
    .actions(&[
        Action::activate(P1, GALVANIZING_SAWSHIP, 0),
        choose(P1, DecisionKind::ChooseObject, ELITE_SPELLBINDER),
    ]);

/// Elite Spellbinder takes Galvanizing Sawship from no charge counters to its threshold of three,
/// beside one Warmaker Gunship below its threshold. The opponent's Gunship is at its own.
const THRESHOLD: Scenario = Scenario::new("station-threshold")
    .at(3, P0, TurnStep::PrecombatMain)
    .permanents(
        P0,
        &[
            Permanent::new(GALVANIZING_SAWSHIP),
            Permanent::new(WARMAKER_GUNSHIP).counters(CounterKind::Charge, 5),
            Permanent::new(SNAPCASTER_MAGE),
            Permanent::new(ELITE_SPELLBINDER),
            PLAINS_,
        ],
    )
    .library(P0, LANDS)
    .permanents(P1, &[REACHED, ISLAND_, PLAINS_])
    .library(P1, LANDS)
    .actions(&[
        Action::activate(P0, GALVANIZING_SAWSHIP, 0),
        choose(P0, DecisionKind::ChooseObject, ELITE_SPELLBINDER),
        Action::Resolve,
    ]);

pub(super) const STATION: &[Scenario] = &[PICK, STACK, THRESHOLD];
