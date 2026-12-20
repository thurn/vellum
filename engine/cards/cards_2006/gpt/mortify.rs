// Generated from the card store by `just card header`: notes go below the end marker.
//! Mortify {1}{W}{B}
//! Instant
//!
//! Destroy target creature or enchantment.
// End of the generated card header.
// Phase draft e83ea928e999: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Mortify
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::ENCHANTMENT),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
