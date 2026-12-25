// Generated from the card store by `just card header`: notes go below the end marker.
//! Sokka's Charge {3}{W}
//! Enchantment
//!
//! During your turn, Allies you control have double strike and lifelink.
// End of the generated card header.
// Provisional (unread ad929725a98b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SokkasCharge
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Ally),
        ])),
        condition: Some(Condition::TurnOf(Players::You)),
        modifications: &[Modification::AddKeywords(
            Keywords::DOUBLE_STRIKE.union(Keywords::LIFELINK),
        )],
    })])
    .card();
