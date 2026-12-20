// Generated from the card store by `just card header`: notes go below the end marker.
//! Altar's Light {2}{W}{W}
//! Instant
//!
//! Exile target artifact or enchantment.
// End of the generated card header.
// Phase draft 2af3900f8df6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AltarsLight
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
