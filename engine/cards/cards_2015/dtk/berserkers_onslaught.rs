// Generated from the card store by `just card header`: notes go below the end marker.
//! Berserkers' Onslaught {3}{R}{R}
//! Enchantment
//!
//! Attacking creatures you control have double strike.
// End of the generated card header.
// Provisional (unread e3921e2ec14b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BerserkersOnslaught
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Attacking,
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
    })])
    .card();
