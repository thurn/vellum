// Generated from the card store by `just card header`: notes go below the end marker.
//! Akroma's Memorial {7}
//! Legendary Artifact
//!
//! Creatures you control have flying, first strike, vigilance, trample, haste, and protection from
//! black and from red.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AkromasMemorial
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        condition: None,
        modifications: &[
            Modification::AddKeywords(
                Keywords::FLYING
                    .union(Keywords::FIRST_STRIKE)
                    .union(Keywords::VIGILANCE)
                    .union(Keywords::TRAMPLE)
                    .union(Keywords::HASTE),
            ),
            Modification::AddProtection(Protection::Colors(Colors::BLACK)),
            Modification::AddProtection(Protection::Colors(Colors::RED)),
        ],
    })])
    .card();
