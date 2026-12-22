// Generated from the card store by `just card header`: notes go below the end marker.
//! Zap {2}{R}
//! Instant
//!
//! Zap deals 1 damage to any target.
//! Draw a card.
// End of the generated card header.
// Phase draft d92f2cbaad9e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Zap
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[deal_damage_to_any_target(1), draw(you(), 1)]))])
    .card();
