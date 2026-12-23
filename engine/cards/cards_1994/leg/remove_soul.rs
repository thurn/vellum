// Generated from the card store by `just card header`: notes go below the end marker.
//! Remove Soul {1}{U}
//! Instant
//!
//! Counter target creature spell.
// End of the generated card header.
// Phase draft 9d6649d8238c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RemoveSoul
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&counter(target()))])
    .card();
