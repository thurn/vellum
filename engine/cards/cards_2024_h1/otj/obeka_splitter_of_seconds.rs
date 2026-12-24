// Generated from the card store by `just card header`: notes go below the end marker.
//! Obeka, Splitter of Seconds {1}{U}{B}{R}
//! Legendary Creature — Ogre Warlock, 2/5
//!
//! Menace
//! Whenever Obeka deals combat damage to a player, you get that many additional upkeep steps after
//! this phase.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ObekaSplitterOfSeconds
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .effect(&additional_step_phases(TurnStep::Upkeep, &Amount::Carried)),
    ])
    .card();
