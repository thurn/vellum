// Generated from the card store by `just card header`: notes go below the end marker.
//! Dark Nourishment {4}{B}
//! Instant
//!
//! Dark Nourishment deals 3 damage to any target. You gain 3 life.
// End of the generated card header.
// Provisional (unread 1ca79204bcd3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DarkNourishment
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            deal_damage_to_any_target(3),
            gain_life(you(), 3),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card();
