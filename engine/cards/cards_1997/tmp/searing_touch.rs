// Generated from the card store by `just card header`: notes go below the end marker.
//! Searing Touch {R}
//! Instant
//!
//! Buyback {4} (You may pay an additional {4} as you cast this spell. If you do, put this card into
//! your hand as it resolves.)
//! Searing Touch deals 1 damage to any target.
// End of the generated card header.
// Phase draft 64bc87ab89cd: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SearingTouch
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1))])
    .casting(&[CastingOption::Buyback(mana("{4}"))])
    .card();
