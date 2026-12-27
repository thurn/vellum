// Generated from the card store by `just card header`: notes go below the end marker.
//! Homicidal Seclusion {4}{B}
//! Enchantment
//!
//! As long as you control exactly one creature, that creature gets +3/+1 and has lifelink.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HomicidalSeclusion
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        condition: Some(Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::InZone(Zone::Battlefield),
            ]))),
            Comparison::Equal,
            Amount::Fixed(1),
        )),
        modifications: &[
            Modification::ModifyPt(3, 1),
            Modification::AddKeywords(Keywords::LIFELINK),
        ],
    })])
    .card();
