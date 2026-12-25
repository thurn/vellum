// Generated from the card store by `just card header`: notes go below the end marker.
//! Mechanized Warfare {1}{R}{R}
//! Enchantment
//!
//! If a red or artifact source you control would deal damage to an opponent or a permanent an
//! opponent controls, it deals that much damage plus 1 instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MechanizedWarfare
    .abilities(&[Ability::replacing(&damage_plus(
        &const {
            DamageMatch {
                source: Filter::All(&[
                    Filter::AnyOf(&[Filter::Colors(Colors::RED), Filter::Types(Types::ARTIFACT)]),
                    Filter::Whose(&Players::You),
                ]),
                to: Some(Recipients::Both(
                    Players::EachOpponent,
                    Objects::All {
                        zone: Zone::Battlefield,
                        filter: Filter::Whose(&Players::EachOpponent),
                    },
                )),
                combat: None,
            }
        },
        1,
    ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
