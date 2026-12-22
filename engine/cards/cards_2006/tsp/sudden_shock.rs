// Generated from the card store by `just card header`: notes go below the end marker.
//! Sudden Shock {1}{R}
//! Instant
//!
//! Split second (As long as this spell is on the stack, players can't cast spells or activate
//! abilities that aren't mana abilities.)
//! Sudden Shock deals 2 damage to any target.
// End of the generated card header.
// Phase draft d58afff00b30: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SuddenShock
    .abilities(&[
        Ability::split_second(),
        Ability::spell()
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(2)),
    ])
    .card();
