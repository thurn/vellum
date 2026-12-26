// Generated from the card store by `just card header`: notes go below the end marker.
//! Deep Freeze {2}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has base power and toughness 0/4, has defender, loses all other abilities,
//! and is a blue Wall in addition to its other colors and types.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeepFreeze
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::LoseAllAbilities,
                Modification::SetBasePt(&Amount::Fixed(0), &Amount::Fixed(4)),
                Modification::AddColors(Colors::BLUE),
                Modification::AddSubtype(Subtype::Wall),
                Modification::AddKeywords(Keywords::DEFENDER),
            ],
        }),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
