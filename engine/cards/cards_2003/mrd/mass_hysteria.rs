// Generated from the card store by `just card header`: notes go below the end marker.
//! Mass Hysteria {R}
//! Enchantment
//!
//! All creatures have haste.
// End of the generated card header.
// Provisional (unread 6baae6fe0f52, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MassHysteria
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::Types(Types::CREATURE)),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::HASTE)],
    })])
    .card();
