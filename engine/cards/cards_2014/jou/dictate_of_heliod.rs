// Generated from the card store by `just card header`: notes go below the end marker.
//! Dictate of Heliod {3}{W}{W}
//! Enchantment
//!
//! Flash
//! Creatures you control get +2/+2.
// End of the generated card header.
// Provisional (unread 69bf65657544, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DictateOfHeliod
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::ModifyPt(2, 2)],
    })])
    .card();
