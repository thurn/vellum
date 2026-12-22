// Generated from the card store by `just card header`: notes go below the end marker.
//! Geistflame {R}
//! Instant
//!
//! Geistflame deals 1 damage to any target.
//! Flashback {3}{R} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Phase draft e90d34a49911: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Geistflame
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{3}{R}"),
        parts: &[],
    }])
    .card();
