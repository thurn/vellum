// Generated from the card store by `just card header`: notes go below the end marker.
//! Ray of Dissolution {2}{W}
//! Instant
//!
//! Destroy target enchantment. You gain 3 life.
// End of the generated card header.
// Provisional (unread b34faf6ca0c6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RayOfDissolution
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ENCHANTMENT),
        ))
        .effect(&sequence(&[destroy(target()), gain_life(you(), 3)]))])
    .card();
