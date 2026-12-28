// Generated from the card store by `just card header`: notes go below the end marker.
//! Kill-Suit Cultist {R}
//! Creature — Goblin Berserker, 1/1
//!
//! This creature attacks each combat if able.
//! {B}, Sacrifice this creature: The next time damage would be dealt to target creature this turn,
//! destroy that creature instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KillSuitCultist
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustAttack(Objects::This),
            when: When::AsUsual,
        }),
        Ability::activated(Cost::of(mana("{B}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::creature())
            .effect(&destroy_instead_of_next_damage(target())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
