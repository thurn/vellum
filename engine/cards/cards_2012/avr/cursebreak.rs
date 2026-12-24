// Generated from the card store by `just card header`: notes go below the end marker.
//! Cursebreak {1}{W}
//! Instant
//!
//! Destroy target enchantment. You gain 2 life.
// End of the generated card header.
// Provisional (unread 907d9feefed2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Cursebreak
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ENCHANTMENT),
        ))
        .effect(&sequence(&[destroy(target()), gain_life(you(), 2)]))])
    .card();
