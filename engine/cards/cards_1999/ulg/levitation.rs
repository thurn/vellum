// Generated from the card store by `just card header`: notes go below the end marker.
//! Levitation {2}{U}{U}
//! Enchantment
//!
//! Creatures you control have flying.
// End of the generated card header.
// Provisional (unread c47b0516791c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Levitation
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::FLYING)],
    })])
    .card();
