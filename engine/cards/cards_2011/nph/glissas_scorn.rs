// Generated from the card store by `just card header`: notes go below the end marker.
//! Glissa's Scorn {1}{G}
//! Instant
//!
//! Destroy target artifact. Its controller loses 1 life.
// End of the generated card header.
// Provisional (unread a037f0d3494d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GlissasScorn
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&sequence(&[
            destroy(target()),
            lose_life(controller_of(target()), 1),
        ]))])
    .card();
