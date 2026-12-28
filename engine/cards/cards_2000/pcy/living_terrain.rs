// Generated from the card store by `just card header`: notes go below the end marker.
//! Living Terrain {2}{G}{G}
//! Enchantment — Aura
//!
//! Enchant land
//! Enchanted land is a 5/6 green Treefolk creature that's still a land.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LivingTerrain
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(land())),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::AddTypes(Types::CREATURE),
                Modification::SetBasePt(&Amount::Fixed(5), &Amount::Fixed(6)),
                Modification::SetColors(Colors::GREEN),
                Modification::AddSubtype(Subtype::Treefolk),
            ],
        }),
    ])
    .card();
