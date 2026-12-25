// Generated from the card store by `just card header`: notes go below the end marker.
//! Amphibian Downpour {2}{U}
//! Enchantment — Aura
//!
//! Flash
//! Storm (When you cast this spell, copy it for each spell cast before it this turn. You may choose
//! new targets for the copies. Copies become tokens.)
//! Enchant creature
//! Enchanted creature loses all abilities and is a blue Frog creature with base power and toughness
//! 1/1.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AmphibianDownpour
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::storm(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::LoseAllAbilities,
                Modification::SetColors(Colors::BLUE),
                Modification::SetTypes(Types::CREATURE),
                Modification::SetSubtype(Subtype::Frog),
                Modification::SetBasePt(&Amount::Fixed(1), &Amount::Fixed(1)),
            ],
        }),
    ])
    .card();
