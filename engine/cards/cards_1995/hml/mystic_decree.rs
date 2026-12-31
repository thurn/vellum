// Generated from the card store by `just card header`: notes go below the end marker.
//! Mystic Decree {2}{U}{U}
//! World Enchantment
//!
//! All creatures lose flying and islandwalk.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MysticDecree
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::Types(Types::CREATURE)),
        condition: None,
        modifications: &[Modification::LoseKeywords(
            Keywords::FLYING.union(Keywords::ISLANDWALK),
        )],
    })])
    .card();
