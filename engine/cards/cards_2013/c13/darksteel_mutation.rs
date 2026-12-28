// Generated from the card store by `just card header`: notes go below the end marker.
//! Darksteel Mutation {1}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature is an Insect artifact creature with base power and toughness 0/1 and has
//! indestructible, and it loses all other abilities, card types, and creature types.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DarksteelMutation
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::SetTypes(Types::ARTIFACT.union(Types::CREATURE)),
                Modification::SetSubtype(Subtype::Insect),
                Modification::SetBasePt(&Amount::Fixed(0), &Amount::Fixed(1)),
                Modification::LoseAllAbilities,
                Modification::AddKeywords(Keywords::INDESTRUCTIBLE),
            ],
        }),
    ])
    .card();
