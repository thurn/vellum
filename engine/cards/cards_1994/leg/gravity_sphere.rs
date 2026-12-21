// Generated from the card store by `just card header`: notes go below the end marker.
//! Gravity Sphere {2}{R}
//! World Enchantment
//!
//! All creatures lose flying.
// End of the generated card header.
// Phase draft 7a0e3f6ac774: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GravitySphere
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::Types(Types::CREATURE)),
        condition: None,
        modifications: &[Modification::LoseKeywords(Keywords::FLYING)],
    })])
    .card();
