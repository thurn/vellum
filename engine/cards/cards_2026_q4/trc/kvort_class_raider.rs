// Generated from the card store by `just card header`: notes go below the end marker.
//! K'Vort-Class Raider {4}
//! Artifact — Spacecraft, 5/3
//!
//! During your turn, this Spacecraft and creatures you control have hexproof.
//! Station (Tap another creature you control: Put charge counters equal to its power on this
//! Spacecraft. Station only as a sorcery. It's an artifact creature at 4+.)
//! 4+ | Flying, menace, haste
// End of the generated card header.
// Provisional (unread e9c57d66afb6, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KvortClassRaider
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::AnyOf(&[
                Filter::OneOf(&Objects::This),
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ])),
            condition: Some(Condition::TurnOf(Players::You)),
            modifications: &[Modification::AddKeywords(Keywords::HEXPROOF)],
        }),
        Ability::station(),
        Ability::static_ability(&LayerSpec::stationed::<4>(&[
            Modification::AddTypes(Types::CREATURE),
            Modification::SetBasePt(&Amount::Fixed(5), &Amount::Fixed(3)),
            Modification::AddKeywords(
                Keywords::FLYING
                    .union(Keywords::MENACE)
                    .union(Keywords::HASTE),
            ),
        ])),
    ])
    .card();
