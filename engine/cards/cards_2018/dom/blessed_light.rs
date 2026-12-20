// Generated from the card store by `just card header`: notes go below the end marker.
//! Blessed Light {4}{W}
//! Instant
//!
//! Exile target creature or enchantment.
// End of the generated card header.
// Phase draft d9c0119ffa85: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlessedLight
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::ENCHANTMENT),
            ]),
        ))
        .effect(&exile(target()))])
    .card();
