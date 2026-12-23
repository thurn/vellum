// Generated from the card store by `just card header`: notes go below the end marker.
//! Negate {1}{U}
//! Instant
//!
//! Counter target noncreature spell.
// End of the generated card header.
// Phase draft 5a7f817394f0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Negate
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::Not(&Filter::Types(Types::CREATURE)),
        ))
        .effect(&counter(target()))])
    .card();
