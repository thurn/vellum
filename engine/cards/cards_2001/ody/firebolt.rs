// Generated from the card store by `just card header`: notes go below the end marker.
//! Firebolt {R}
//! Sorcery
//!
//! Firebolt deals 2 damage to any target.
//! Flashback {4}{R} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Phase draft ea75ff5e407c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Firebolt
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(2))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{4}{R}"),
        parts: &[],
    }])
    .card();
