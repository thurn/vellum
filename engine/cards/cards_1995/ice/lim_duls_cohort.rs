// Generated from the card store by `just card header`: notes go below the end marker.
//! Lim-Dûl's Cohort {1}{B}{B}
//! Creature — Zombie, 2/3
//!
//! Whenever this creature blocks or becomes blocked by a creature, that creature can't be
//! regenerated this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LimDulsCohort
    .abilities(&[
        Ability::triggered(&Trigger::blocks_or_becomes_blocked_by(&creature())).effect(
            &change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::Regenerate(Objects::TriggeredOn),
                    when: When::Never,
                },
                Duration::EndOfTurn,
            ),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
