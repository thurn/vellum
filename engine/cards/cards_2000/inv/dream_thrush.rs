// Generated from the card store by `just card header`: notes go below the end marker.
//! Dream Thrush {1}{U}
//! Creature — Bird, 1/1
//!
//! Flying
//! {T}: Target land becomes the basic land type of your choice until end of turn.
// End of the generated card header.
// Provisional (unread 5e656de4e847, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DreamThrush
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&modify(
            target(),
            &[Modification::Chosen {
                kind: ChosenKind::BasicLandType,
                set: true,
            }],
            Duration::EndOfTurn,
        ))])
    .card();
