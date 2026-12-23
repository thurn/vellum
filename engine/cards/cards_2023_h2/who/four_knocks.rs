// Generated from the card store by `just card header`: notes go below the end marker.
//! Four Knocks {2}{W}
//! Enchantment
//!
//! Vanishing 4 (This enchantment enters with four time counters on it. At the beginning of your
//! upkeep, remove a time counter from it. When the last is removed, sacrifice it.)
//! At the beginning of your first main phase, draw a card.
// End of the generated card header.
// Phase draft e75f6c833cb9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FourKnocks
    .abilities(&[
        Ability::vanishing(4),
        Ability::vanishing_upkeep(),
        Ability::vanishing_sacrifice(),
        Ability::triggered(&Trigger::step(TurnStep::PrecombatMain, Players::You))
            .effect(&draw(you(), 1)),
    ])
    .card();
