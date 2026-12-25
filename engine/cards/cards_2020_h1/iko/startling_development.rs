// Generated from the card store by `just card header`: notes go below the end marker.
//! Startling Development {1}{U}
//! Instant
//!
//! Until end of turn, target creature becomes a blue Serpent with base power and toughness 4/4.
//! Cycling {1} ({1}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread 77e3d969a4cd, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StartlingDevelopment
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[
                    Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(4)),
                    Modification::SetColors(Colors::BLUE),
                    Modification::AddTypes(Types::CREATURE),
                    Modification::SetSubtype(Subtype::Serpent),
                ],
                Duration::EndOfTurn,
            )),
        Ability::cycling(mana("{1}")),
    ])
    .card();
