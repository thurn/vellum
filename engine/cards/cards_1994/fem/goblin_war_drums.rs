// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin War Drums {2}{R}
//! Enchantment
//!
//! Creatures you control have menace. (They can't be blocked except by two or more creatures.)
// End of the generated card header.
// Provisional (unread ba2ed68bb689, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinWarDrums
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::MENACE)],
    })])
    .card();
