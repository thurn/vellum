// Generated from the card store by `just card header`: notes go below the end marker.
//! Make Your Move {2}{W}
//! Instant
//!
//! Destroy target artifact, enchantment, or creature with power 4 or greater.
// End of the generated card header.
// Phase draft 0cc368f62be6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MakeYourMove
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::ENCHANTMENT),
                Filter::All(&[Filter::Types(Types::CREATURE), power_at_least(4)]),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
