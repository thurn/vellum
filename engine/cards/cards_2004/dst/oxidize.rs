// Generated from the card store by `just card header`: notes go below the end marker.
//! Oxidize {G}
//! Instant
//!
//! Destroy target artifact. It can't be regenerated.
// End of the generated card header.
// Provisional (unread c60fad2babe8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Oxidize
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&destroy_without_regeneration(target()))])
    .card();
