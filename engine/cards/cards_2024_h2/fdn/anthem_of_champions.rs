// Generated from the card store by `just card header`: notes go below the end marker.
//! Anthem of Champions {G}{W}
//! Enchantment
//!
//! Creatures you control get +1/+1.
// End of the generated card header.
// Provisional (unread 8f2153574af4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AnthemOfChampions
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::ModifyPt(1, 1)],
    })])
    .card();
