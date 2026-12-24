// Generated from the card store by `just card header`: notes go below the end marker.
//! Fracture {W}{B}
//! Instant
//!
//! Destroy target artifact, enchantment, or planeswalker.
// End of the generated card header.
// Provisional (unread 7cab94f44f74, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Fracture
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::ENCHANTMENT),
                Filter::Types(Types::PLANESWALKER),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
