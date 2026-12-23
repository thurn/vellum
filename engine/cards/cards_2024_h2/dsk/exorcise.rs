// Generated from the card store by `just card header`: notes go below the end marker.
//! Exorcise {1}{W}
//! Sorcery
//!
//! Exile target artifact, enchantment, or creature with power 4 or greater.
// End of the generated card header.
// Phase draft 0cbbf560a6dc: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Exorcise
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::ENCHANTMENT),
                Filter::All(&[Filter::Types(Types::CREATURE), power_at_least(4)]),
            ]),
        ))
        .effect(&exile(target()))])
    .card();
