// Generated from the card store by `just card header`: notes go below the end marker.
//! Nylea's Forerunner {4}{G}
//! Enchantment Creature — Beast, 5/3
//!
//! Trample
//! Other creatures you control have trample.
// End of the generated card header.
// Provisional (unread 0798b621c8e8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NyleasForerunner
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::TRAMPLE)],
    })])
    .card();
