// Generated from the card store by `just card header`: notes go below the end marker.
//! Knighthood {2}{W}
//! Enchantment
//!
//! Creatures you control have first strike.
// End of the generated card header.
// Provisional (unread 2937ad7423d8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Knighthood
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
    })])
    .card();
