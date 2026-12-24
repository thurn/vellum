// Generated from the card store by `just card header`: notes go below the end marker.
//! Sudden Shock {1}{R}
//! Instant
//!
//! Split second (As long as this spell is on the stack, players can't cast spells or activate
//! abilities that aren't mana abilities.)
//! Sudden Shock deals 2 damage to any target.
// End of the generated card header.
// Provisional (unread d58afff00b30, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SuddenShock
    .abilities(&[
        Ability::split_second(),
        Ability::spell()
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(2)),
    ])
    .card();
