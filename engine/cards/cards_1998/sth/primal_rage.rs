// Generated from the card store by `just card header`: notes go below the end marker.
//! Primal Rage {1}{G}
//! Enchantment
//!
//! Creatures you control have trample. (A creature with trample can deal excess combat damage to
//! the player or planeswalker it's attacking.)
// End of the generated card header.
// Provisional (unread b35fd01bbe33, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PrimalRage
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::TRAMPLE)],
    })])
    .card();
