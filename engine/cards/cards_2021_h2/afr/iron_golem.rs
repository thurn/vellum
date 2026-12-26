// Generated from the card store by `just card header`: notes go below the end marker.
//! Iron Golem {4}
//! Artifact Creature — Golem, 5/3
//!
//! Vigilance
//! This creature attacks or blocks each combat if able.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IronGolem
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustAttack(Objects::This),
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BlocksAnyIfAble(Objects::This),
            when: When::AsUsual,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
