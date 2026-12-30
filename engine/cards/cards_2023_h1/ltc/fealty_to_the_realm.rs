// Generated from the card store by `just card header`: notes go below the end marker.
//! Fealty to the Realm {4}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! When this Aura enters, you become the monarch.
//! The monarch controls enchanted creature.
//! Enchanted creature attacks each combat if able and can't attack you.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FealtyToTheRealm
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        when_enters(&become_monarch(you())),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ControlledByMonarch],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustAttack(Objects::AttachedTo),
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::AttackYou(Objects::AttachedTo),
            when: When::Never,
        }),
    ])
    .wordings(&[Wording::of(3).joined(&[Join::And])])
    .card()
    .creating(&[&crate::designations::THE_MONARCH]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
