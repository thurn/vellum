// Generated from the card store by `just card header`: notes go below the end marker.
//! Boldwyr Aggressor {3}{R}{R}
//! Creature — Giant Warrior, 2/5
//!
//! Double strike
//! Other Giants you control have double strike.
// End of the generated card header.
// Provisional (unread ecfd40d10ed9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BoldwyrAggressor
    .keywords(Keywords::DOUBLE_STRIKE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Giant),
        ]))),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
    })])
    .card();
