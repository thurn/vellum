// Generated from the card store by `just card header`: notes go below the end marker.
//! Lush Growth {G}
//! Enchantment — Aura
//!
//! Enchant land
//! Enchanted land is a Mountain, Forest, and Plains.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LushGrowth
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::LAND))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::SetLandTypes(
                BasicLandTypes::MOUNTAIN
                    .union(BasicLandTypes::FOREST)
                    .union(BasicLandTypes::PLAINS),
            )],
        }),
    ])
    .card();
