// Generated from the card store by `just card header`: notes go below the end marker.
//! Nature's Revolt {3}{G}{G}
//! Enchantment
//!
//! All lands are 2/2 creatures that are still lands.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NaturesRevolt
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::Types(Types::LAND)),
        condition: None,
        modifications: &[
            Modification::SetBasePt(&Amount::Fixed(2), &Amount::Fixed(2)),
            Modification::AddTypes(Types::CREATURE),
        ],
    })])
    .card();
