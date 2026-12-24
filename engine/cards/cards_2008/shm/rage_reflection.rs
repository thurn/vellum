// Generated from the card store by `just card header`: notes go below the end marker.
//! Rage Reflection {4}{R}{R}
//! Enchantment
//!
//! Creatures you control have double strike.
// End of the generated card header.
// Provisional (unread b0f394919686, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RageReflection
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
    })])
    .card();
