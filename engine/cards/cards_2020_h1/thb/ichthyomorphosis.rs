// Generated from the card store by `just card header`: notes go below the end marker.
//! Ichthyomorphosis {2}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature loses all abilities and is a blue Fish with base power and toughness 0/1.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Ichthyomorphosis
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::LoseAllAbilities,
                Modification::SetColors(Colors::BLUE),
                Modification::SetSubtype(Subtype::Fish),
                Modification::SetBasePt(&Amount::Fixed(0), &Amount::Fixed(1)),
            ],
        }),
    ])
    .card();
