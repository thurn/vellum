// Generated from the card store by `just card header`: notes go below the end marker.
//! Smother {1}{B}
//! Instant
//!
//! Destroy target creature with mana value 3 or less. It can't be regenerated.
// End of the generated card header.
// Phase draft f572c8edf5da: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Smother
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), mana_value_at_most(3)]),
        ))
        .effect(&destroy_without_regeneration(target()))])
    .card();
