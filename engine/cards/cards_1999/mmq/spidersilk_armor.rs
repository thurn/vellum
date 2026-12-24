// Generated from the card store by `just card header`: notes go below the end marker.
//! Spidersilk Armor {2}{G}
//! Enchantment
//!
//! Creatures you control get +0/+1 and have reach. (They can block creatures with flying.)
// End of the generated card header.
// Provisional (unread 29e4f13d8def, rulings, ui): `just set debt` says what is left to settle.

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
