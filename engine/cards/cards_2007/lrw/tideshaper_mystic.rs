// Generated from the card store by `just card header`: notes go below the end marker.
//! Tideshaper Mystic {U}
//! Creature — Merfolk Wizard, 1/1
//!
//! {T}: Target land becomes the basic land type of your choice until end of turn. Activate only
//! during your turn.
// End of the generated card header.
// Provisional (unread ee4ec0bb7939, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TideshaperMystic
    .abilities(&[Ability::activated(Cost::TAP)
        .during_your_turn()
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
