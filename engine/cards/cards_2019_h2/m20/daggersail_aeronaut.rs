// Generated from the card store by `just card header`: notes go below the end marker.
//! Daggersail Aeronaut {3}{R}
//! Creature — Goblin, 3/2
//!
//! During your turn, this creature has flying.
// End of the generated card header.
// Provisional (unread f9a6fc4f341c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DaggersailAeronaut
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::TurnOf(Players::You)),
        modifications: &[Modification::AddKeywords(Keywords::FLYING)],
    })])
    .card();
