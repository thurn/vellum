// Generated from the card store by `just card header`: notes go below the end marker.
//! Enchanted River's Grasp {2}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! When this Aura enters, tap enchanted creature and remove all counters from it.
//! Enchanted creature loses all abilities and doesn't untap during its controller's untap step.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Objects;

pub static CARD: CardDef = Printed::EnchantedRiversGrasp
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        when_enters(&sequence(&[
            Effect::Tap(Objects::AttachedTo),
            remove_all_counters(Objects::AttachedTo),
        ])),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::LoseAllAbilities],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::AttachedTo),
            when: When::Never,
        })
        .in_paragraph_before(),
    ])
    .wordings(&[
        Wording::of(1)
            .joined(&[Join::And])
            .refers(&[(2, Reference::It)]),
        Wording::of(2).refers(&[(1, Reference::It)]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
