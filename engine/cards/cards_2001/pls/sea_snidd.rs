// Generated from the card store by `just card header`: notes go below the end marker.
//! Sea Snidd {4}{U}
//! Creature — Beast, 3/3
//!
//! {T}: Target land becomes the basic land type of your choice until end of turn.
// End of the generated card header.
// Provisional (unread bd4eb444da12, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeaSnidd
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
