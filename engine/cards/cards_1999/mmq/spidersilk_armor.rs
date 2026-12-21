// Generated from the card store by `just card header`: notes go below the end marker.
//! Spidersilk Armor {2}{G}
//! Enchantment
//!
//! Creatures you control get +0/+1 and have reach. (They can block creatures with flying.)
// End of the generated card header.
// Phase draft 29e4f13d8def: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpidersilkArmor
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        condition: None,
        modifications: &[
            Modification::ModifyPt(0, 1),
            Modification::AddKeywords(Keywords::REACH),
        ],
    })])
    .card();
