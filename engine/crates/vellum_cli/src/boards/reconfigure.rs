//! Boards whose Equipment offers two activated abilities.

use vellum_card_names::names::{
    ARTERIAL_ALCHEMY, GRIZZLY_BEARS, ISLAND, LION_SASH, MOUNTAIN, PLAINS, WETLAND_SAMBAR,
};
use vellum_engine::TurnStep;
use vellum_scenario::{P0, P1, Permanent, Scenario};

use super::shorthand::{ISLAND_, LANDS, PLAINS_};

/// Lion Sash is a creature beside Grizzly Bears, so it can attach and has nothing to unattach
/// from: its choice shows one of reconfigure's abilities dimmed beside the other.
pub(super) const RECONFIGURE: &[Scenario] = &[
    // A Blood that Arterial Alchemy makes Equipment: pressing it offers its draw and its equip.
    Scenario::new("blood-abilities")
        .at(3, P0, TurnStep::PrecombatMain)
        .hand(P0, &[ISLAND])
        .battlefield(
            P0,
            &[
                ARTERIAL_ALCHEMY,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                GRIZZLY_BEARS,
            ],
        )
        .permanents(P0, &[Permanent::token("Blood Token")])
        .library(P0, LANDS)
        .library(P1, LANDS),
    Scenario::new("reconfigure")
        .at(3, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[LION_SASH, GRIZZLY_BEARS, PLAINS, PLAINS, PLAINS])
        .library(P0, LANDS)
        .permanents(P1, &[Permanent::new(WETLAND_SAMBAR), ISLAND_, PLAINS_])
        .library(P1, LANDS),
];
