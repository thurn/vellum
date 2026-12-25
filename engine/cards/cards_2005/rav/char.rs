// Generated from the card store by `just card header`: notes go below the end marker.
//! Char {2}{R}
//! Instant
//!
//! Char deals 4 damage to any target and 2 damage to you.
// End of the generated card header.
// Provisional (unread 68ff6b6e1d5e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Char
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            deal_damage_to_any_target(4),
            deal_damage_to(you(), 2),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
