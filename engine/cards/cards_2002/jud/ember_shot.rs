// Generated from the card store by `just card header`: notes go below the end marker.
//! Ember Shot {6}{R}
//! Instant
//!
//! Ember Shot deals 3 damage to any target.
//! Draw a card.
// End of the generated card header.
// Phase draft 027239f81974: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EmberShot
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[deal_damage_to_any_target(3), draw(you(), 1)]))])
    .card();
