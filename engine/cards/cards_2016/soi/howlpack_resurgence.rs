// Generated from the card store by `just card header`: notes go below the end marker.
//! Howlpack Resurgence {2}{G}
//! Enchantment
//!
//! Flash
//! Each creature you control that's a Wolf or a Werewolf gets +1/+1 and has trample.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HowlpackResurgence
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::AnyOf(&[
                Filter::Subtype(Subtype::Wolf),
                Filter::Subtype(Subtype::Werewolf),
            ]),
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        condition: None,
        modifications: &[
            Modification::ModifyPt(1, 1),
            Modification::AddKeywords(Keywords::TRAMPLE),
        ],
    })])
    .card();
