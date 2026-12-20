// Generated from the card store by `just card header`: notes go below the end marker.
//! Fracture {W}{B}
//! Instant
//!
//! Destroy target artifact, enchantment, or planeswalker.
// End of the generated card header.
// Phase draft 7cab94f44f74: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
