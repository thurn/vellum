// Generated from the card store by `just card header`: notes go below the end marker.
//! Erase {W}
//! Instant
//!
//! Exile target enchantment.
// End of the generated card header.
// Phase draft 131483f7ff1d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Erase
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ENCHANTMENT),
        ))
        .effect(&exile(target()))])
    .card();
