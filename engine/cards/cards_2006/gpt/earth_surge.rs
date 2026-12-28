// Generated from the card store by `just card header`: notes go below the end marker.
//! Earth Surge {3}{G}
//! Enchantment
//!
//! Each land gets +2/+2 as long as it's a creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EarthSurge
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Types(Types::CREATURE),
        ])),
        condition: None,
        modifications: &[Modification::ModifyPt(2, 2)],
    })])
    .card();
