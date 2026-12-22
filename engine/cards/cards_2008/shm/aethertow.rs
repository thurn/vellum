// Generated from the card store by `just card header`: notes go below the end marker.
//! Aethertow {3}{W/U}
//! Instant
//!
//! Put target attacking or blocking creature on top of its owner's library.
//! Conspire (As you cast this spell, you may tap two untapped creatures you control that share a
//! color with it. When you do, copy it and you may choose a new target for the copy.)
// End of the generated card header.
// Phase draft d14a77007ba4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Aethertow
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::AnyOf(&[Filter::Attacking, Filter::Blocking]),
            ]),
        ))
        .effect(&put_into_library(target(), LibraryPosition::Top))])
    .casting(&[CastingOption::Conspire])
    .card();
