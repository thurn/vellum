// Generated from the card store by `just card header`: notes go below the end marker.
//! Sneaky Homunculus {1}{U}
//! Creature — Homunculus Illusion, 1/1
//!
//! This creature can't block or be blocked by creatures with power 2 or greater.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SneakyHomunculus
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BlocksOnly {
                blockers: Objects::This,
                attackers: &Filter::Not(&power_at_least(2)),
            },
            when: When::AsUsual,
        }),
        Ability::rule_change(&blocked_by(
            Objects::This,
            BlockedBy::Matching(&power_at_least(2)),
        ))
        .in_paragraph_before(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
