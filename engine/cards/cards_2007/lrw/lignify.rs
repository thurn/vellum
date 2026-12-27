// Generated from the card store by `just card header`: notes go below the end marker.
//! Lignify {1}{G}
//! Kindred Enchantment — Treefolk Aura
//!
//! Enchant creature
//! Enchanted creature is a Treefolk with base power and toughness 0/4 and loses all abilities.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Lignify
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::SetSubtype(Subtype::Treefolk),
                Modification::SetBasePt(&Amount::Fixed(0), &Amount::Fixed(4)),
                Modification::LoseAllAbilities,
            ],
        }),
    ])
    .card();
