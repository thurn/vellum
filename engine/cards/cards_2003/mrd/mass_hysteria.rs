// Generated from the card store by `just card header`: notes go below the end marker.
//! Mass Hysteria {R}
//! Enchantment
//!
//! All creatures have haste.
// End of the generated card header.
// Phase draft 6baae6fe0f52: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MassHysteria
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::Types(Types::CREATURE)),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::HASTE)],
    })])
    .card();
