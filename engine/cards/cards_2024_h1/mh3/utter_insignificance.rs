// Generated from the card store by `just card header`: notes go below the end marker.
//! Utter Insignificance {1}{U}
//! Enchantment — Aura
//!
//! Flash
//! Enchant creature
//! Enchanted creature loses all abilities and has base power and toughness 1/1.
//! {2}{C}: Exile enchanted creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UtterInsignificance
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::LoseAllAbilities,
                Modification::SetBasePt(&Amount::Fixed(1), &Amount::Fixed(1)),
            ],
        }),
        Ability::activated(Cost::mana(mana("{2}{C}"))).effect(&exile(Objects::AttachedTo)),
    ])
    .card();
