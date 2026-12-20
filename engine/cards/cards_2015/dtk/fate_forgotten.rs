// Generated from the card store by `just card header`: notes go below the end marker.
//! Fate Forgotten {2}{W}
//! Instant
//!
//! Exile target artifact or enchantment.
// End of the generated card header.
// Phase draft 775c6b154c9b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FateForgotten
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::ENCHANTMENT),
            ]),
        ))
        .effect(&exile(target()))])
    .card();
