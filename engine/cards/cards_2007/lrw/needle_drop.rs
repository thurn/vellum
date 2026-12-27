// Generated from the card store by `just card header`: notes go below the end marker.
//! Needle Drop {R}
//! Instant
//!
//! Needle Drop deals 1 damage to any target that was dealt damage this turn.
//! Draw a card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NeedleDrop
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target_dealt_damage())
        .effect(&sequence(&[deal_damage_to_any_target(1), draw(you(), 1)]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card();
