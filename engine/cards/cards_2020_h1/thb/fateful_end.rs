// Generated from the card store by `just card header`: notes go below the end marker.
//! Fateful End {2}{R}
//! Instant
//!
//! Fateful End deals 3 damage to any target. Scry 1.
// End of the generated card header.
// Provisional (unread 80c4091e5e26, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FatefulEnd
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[deal_damage_to_any_target(3), scry(you(), 1)]))])
    .card();
