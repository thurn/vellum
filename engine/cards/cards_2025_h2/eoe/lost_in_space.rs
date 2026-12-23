// Generated from the card store by `just card header`: notes go below the end marker.
//! Lost in Space {3}{U}
//! Instant
//!
//! Target artifact or creature's owner puts it on their choice of the top or bottom of their
//! library. Surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LostInSpace
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ARTIFACT.union(Types::CREATURE)),
        ))
        .effect(&sequence(&[
            put_into_library(target(), LibraryPosition::TopOrBottom),
            surveil(you(), 1),
        ]))])
    .card();
