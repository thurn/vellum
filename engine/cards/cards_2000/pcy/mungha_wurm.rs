// Generated from the card store by `just card header`: notes go below the end marker.
//! Mungha Wurm {2}{G}{G}
//! Creature — Wurm, 6/5
//!
//! You can't untap more than one land during your untap step.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MunghaWurm
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::UntapAtMost {
            permanents: Filter::Types(Types::LAND),
            limit: 1,
        },
        when: When::Never,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
