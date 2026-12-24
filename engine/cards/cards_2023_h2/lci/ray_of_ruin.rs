// Generated from the card store by `just card header`: notes go below the end marker.
//! Ray of Ruin {4}{B}
//! Sorcery
//!
//! Exile target creature, Vehicle, or nonbasic land. Scry 1. (Look at the top card of your library.
//! You may put that card on the bottom.)
// End of the generated card header.
// Provisional (unread 9710990005b1, rulings, ui): `just set debt` says what is left to settle.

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
