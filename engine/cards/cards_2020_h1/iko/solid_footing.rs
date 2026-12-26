// Generated from the card store by `just card header`: notes go below the end marker.
//! Solid Footing {W}
//! Enchantment — Aura
//!
//! Flash
//! Enchant creature
//! Enchanted creature gets +1/+1.
//! As long as enchanted creature has vigilance, it assigns combat damage equal to its toughness
//! rather than its power.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SolidFooting
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::rule_change(&assigns_combat_damage(
            Objects::AttachedTo,
            Assigns::Toughness,
        ))
        .only_if(&Condition::Is(
            Objects::AttachedTo,
            Filter::Keywords(Keywords::VIGILANCE),
        )),
    ])
    .wordings(&[Wording::of(2).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
