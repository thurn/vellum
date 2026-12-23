// Generated from the card store by `just card header`: notes go below the end marker.
//! Plasma Cascade {2}{R}
//! Instant
//!
//! Plasma Cascade deals 3 damage to any target. You may discard a card. If you do, draw a card.
// End of the generated card header.
// Phase draft bf13194fbf28: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PlasmaCascade
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            deal_damage_to_any_target(3),
            may(you(), &discard(you(), 1)),
            if_then(Condition::Did, &draw(you(), 1)),
        ]))])
    .card();
