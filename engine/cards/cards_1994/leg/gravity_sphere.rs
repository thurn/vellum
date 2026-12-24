// Generated from the card store by `just card header`: notes go below the end marker.
//! Gravity Sphere {2}{R}
//! World Enchantment
//!
//! All creatures lose flying.
// End of the generated card header.
// Provisional (unread 7a0e3f6ac774, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GravitySphere
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::Types(Types::CREATURE)),
        condition: None,
        modifications: &[Modification::LoseKeywords(Keywords::FLYING)],
    })])
    .card();
