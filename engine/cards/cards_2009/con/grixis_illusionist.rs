// Generated from the card store by `just card header`: notes go below the end marker.
//! Grixis Illusionist {U}
//! Creature — Human Wizard, 1/1
//!
//! {T}: Target land you control becomes the basic land type of your choice until end of turn.
// End of the generated card header.
// Provisional (unread 427b0d867781, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GrixisIllusionist
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]),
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
