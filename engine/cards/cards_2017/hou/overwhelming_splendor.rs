// Generated from the card store by `just card header`: notes go below the end marker.
//! Overwhelming Splendor {6}{W}{W}
//! Enchantment — Aura Curse
//!
//! Enchant player
//! Creatures enchanted player controls lose all abilities and have base power and toughness 1/1.
//! Enchanted player can't activate abilities that aren't mana abilities or loyalty abilities.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OverwhelmingSplendor
    .abilities(&[
        Ability::spell().target(&TargetSpec::player()),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                creature(),
                Filter::Whose(&Players::Enchanted),
            ])),
            condition: None,
            modifications: &[
                Modification::LoseAllAbilities,
                Modification::SetBasePt(&Amount::Fixed(1), &Amount::Fixed(1)),
            ],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::Enchanted,
            what: Governed::ActivateAbilitiesExceptManaAndLoyalty(AbilitySources::Any),
            when: When::Never,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
