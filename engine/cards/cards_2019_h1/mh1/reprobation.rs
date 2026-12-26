// Generated from the card store by `just card header`: notes go below the end marker.
//! Reprobation {1}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature loses all abilities and is a Coward creature with base power and toughness
//! 0/1. (It keeps all supertypes but loses all other types and creature types.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Reprobation
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::LoseAllAbilities,
                Modification::SetTypes(Types::CREATURE),
                Modification::SetBasePt(&Amount::Fixed(0), &Amount::Fixed(1)),
                Modification::SetSubtype(Subtype::Coward),
            ],
        }),
    ])
    .card();
