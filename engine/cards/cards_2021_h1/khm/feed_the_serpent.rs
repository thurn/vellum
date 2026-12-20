// Generated from the card store by `just card header`: notes go below the end marker.
//! Feed the Serpent {2}{B}{B}
//! Instant
//!
//! Exile target creature or planeswalker.
// End of the generated card header.
// Phase draft 552747ae0920: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FeedTheSerpent
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::PLANESWALKER),
            ]),
        ))
        .effect(&exile(target()))])
    .card();
