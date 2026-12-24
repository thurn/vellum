// Generated from the card store by `just card header`: notes go below the end marker.
//! Nature's Claim {G}
//! Instant
//!
//! Destroy target artifact or enchantment. Its controller gains 4 life.
// End of the generated card header.
// Provisional (unread 1c5f3a69ff5c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NaturesClaim
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::ENCHANTMENT),
            ]),
        ))
        .effect(&sequence(&[
            destroy(target()),
            gain_life(controller_of(target()), 4),
        ]))])
    .card();
