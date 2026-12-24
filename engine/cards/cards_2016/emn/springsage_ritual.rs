// Generated from the card store by `just card header`: notes go below the end marker.
//! Springsage Ritual {3}{G}
//! Instant
//!
//! Destroy target artifact or enchantment. You gain 4 life.
// End of the generated card header.
// Provisional (unread 8f34124fb318, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpringsageRitual
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::ENCHANTMENT),
            ]),
        ))
        .effect(&sequence(&[destroy(target()), gain_life(you(), 4)]))])
    .card();
