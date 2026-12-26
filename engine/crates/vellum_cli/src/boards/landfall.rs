//! Boards that show landfall triggers and the choices among a card's spell, land and kicked
//! casts.

use vellum_card_names::names::{
    AKOUM_HELLHOUND, BALA_GED_RECOVERY, BRIGHTCLIMB_PATHWAY, COUNTERSPELL, FOREST, GRIZZLY_BEARS,
    HILL_GIANT, ISLAND, LEONIN_SCIMITAR, MAKINDI_OX, PLAINS, THIEVING_SKYDIVER, TRINKET_MAGE,
};
use vellum_engine::TurnStep;
use vellum_scenario::{P0, P1, Scenario};

use super::shorthand::{LANDS, play_land};

/// Two creatures an Ox could tap, and one of its controller's own that it can't.
const OX: Scenario = Scenario::new("landfall-target")
    .at(3, P0, TurnStep::PrecombatMain)
    .hand(P0, &[PLAINS])
    .battlefield(P0, &[MAKINDI_OX, PLAINS, PLAINS])
    .library(P0, LANDS)
    .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT, ISLAND])
    .library(P1, LANDS);

const RECOVERY: Scenario = Scenario::new("ways-land-face")
    .at(3, P0, TurnStep::PrecombatMain)
    .hand(P0, &[BALA_GED_RECOVERY, FOREST])
    .battlefield(P0, &[FOREST, FOREST, FOREST])
    .graveyard(P0, &[TRINKET_MAGE, GRIZZLY_BEARS])
    .library(P0, LANDS)
    .library(P1, LANDS);

/// Two lands pay for Thieving Skydiver alone, and each further land adds 1 to the X that its
/// kicker can have.
const SKYDIVER: Scenario = Scenario::new("ways-kicker-x")
    .at(3, P0, TurnStep::PrecombatMain)
    .hand(P0, &[THIEVING_SKYDIVER])
    .library(P0, LANDS)
    .battlefield(P1, &[LEONIN_SCIMITAR, HILL_GIANT])
    .library(P1, LANDS);

pub(super) const LANDFALL: &[Scenario] = &[
    OX.actions(&[play_land(P0, PLAINS)]),
    // A targeted and an untargeted landfall ability trigger on the same land.
    OX.titled("landfall-trigger-order")
        .battlefield(P0, &[MAKINDI_OX, AKOUM_HELLHOUND, PLAINS])
        .actions(&[play_land(P0, PLAINS)]),
    RECOVERY,
    // The land play is spent, so a click casts the spell without asking which face.
    RECOVERY
        .titled("ways-land-face-spent")
        .actions(&[play_land(P0, FOREST)]),
    // Too few lands for the spell, so a click plays the land without asking which face.
    RECOVERY
        .titled("ways-land-face-only")
        .battlefield(P0, &[FOREST, FOREST]),
    // Both faces are lands, and a click asks which to play.
    Scenario::new("ways-pathway")
        .at(3, P0, TurnStep::PrecombatMain)
        .hand(P0, &[BRIGHTCLIMB_PATHWAY, COUNTERSPELL])
        .battlefield(P0, &[ISLAND, PLAINS])
        .library(P0, LANDS)
        .battlefield(P1, &[HILL_GIANT, ISLAND])
        .library(P1, LANDS),
    SKYDIVER.battlefield(P0, &[ISLAND; 3]),
    SKYDIVER
        .titled("ways-kicker-x-unpaid")
        .battlefield(P0, &[ISLAND; 2]),
];
