// Generated from the card store by `just card header`: notes go below the end marker.
//! Gruul War Chant {2}{R}{G}
//! Enchantment
//!
//! Attacking creatures you control get +1/+0 and have menace.
// End of the generated card header.
// Provisional (unread dda97b531b60, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GruulWarChant
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Attacking,
        ])),
        condition: None,
        modifications: &[
            Modification::ModifyPt(1, 0),
            Modification::AddKeywords(Keywords::MENACE),
        ],
    })])
    .card();
