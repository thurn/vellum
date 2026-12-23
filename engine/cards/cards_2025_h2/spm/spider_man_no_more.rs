// Generated from the card store by `just card header`: notes go below the end marker.
//! Spider-Man No More {1}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature is a Citizen with base power and toughness 1/1. It has defender and loses all
//! other abilities. (It also loses all other creature types.)
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpiderManNoMore
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::SetSubtype(Subtype::Citizen),
                Modification::SetBasePt(&Amount::Fixed(1), &Amount::Fixed(1)),
                Modification::LoseAllAbilities,
                Modification::AddKeywords(Keywords::DEFENDER),
            ],
        }),
    ])
    .card();
