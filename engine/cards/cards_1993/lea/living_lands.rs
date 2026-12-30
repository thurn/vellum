// Generated from the card store by `just card header`: notes go below the end marker.
//! Living Lands {3}{G}
//! Enchantment
//!
//! All Forests are 1/1 creatures that are still lands.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LivingLands
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::Subtype(Subtype::Forest)),
        condition: None,
        modifications: &[
            Modification::SetBasePt(&Amount::Fixed(1), &Amount::Fixed(1)),
            Modification::AddTypes(Types::CREATURE),
        ],
    })])
    .card();
