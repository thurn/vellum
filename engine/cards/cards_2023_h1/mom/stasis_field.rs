// Generated from the card store by `just card header`: notes go below the end marker.
//! Stasis Field {1}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has base power and toughness 0/2, has defender, and loses all other
//! abilities.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StasisField
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::LoseAllAbilities,
                Modification::SetBasePt(&Amount::Fixed(0), &Amount::Fixed(2)),
                Modification::AddKeywords(Keywords::DEFENDER),
            ],
        }),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::And])])
    .card();
