// Generated from the card store by `just card header`: notes go below the end marker.
//! Phantasmal Terrain {U}{U}
//! Enchantment — Aura
//!
//! Enchant land
//! As this Aura enters, choose a basic land type.
//! Enchanted land is the chosen type.
// End of the generated card header.
// Provisional (unread 120008d57e08, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhantasmalTerrain
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::LAND))),
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::BasicLandType)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::Chosen {
                kind: ChosenKind::BasicLandType,
                set: true,
            }],
        }),
    ])
    .card();
