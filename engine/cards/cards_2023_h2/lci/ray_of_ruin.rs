// Generated from the card store by `just card header`: notes go below the end marker.
//! Ray of Ruin {4}{B}
//! Sorcery
//!
//! Exile target creature, Vehicle, or nonbasic land. Scry 1. (Look at the top card of your library.
//! You may put that card on the bottom.)
// End of the generated card header.
// Phase draft 9710990005b1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RayOfRuin
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Vehicle),
                Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Not(&Filter::Supertypes(Supertypes::BASIC)),
                ]),
            ]),
        ))
        .effect(&sequence(&[exile(target()), scry(you(), 1)]))])
    .card();
