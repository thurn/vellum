// Generated from the card store by `just card header`: notes go below the end marker.
//! Thunderclap Wyvern {2}{W}{U}
//! Creature — Drake, 2/3
//!
//! Flash (You may cast this spell any time you could cast an instant.)
//! Flying
//! Other creatures you control with flying get +1/+1.
// End of the generated card header.
// Provisional (unread 7d6b537758d2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThunderclapWyvern
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Keywords(Keywords::FLYING),
        ]))),
        condition: None,
        modifications: &[Modification::ModifyPt(1, 1)],
    })])
    .card();
