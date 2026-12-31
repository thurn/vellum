// Generated from the card store by `just card header`: notes go below the end marker.
//! Phyrexian Marauder {X}
//! Artifact Creature — Phyrexian Construct, 0/0
//!
//! This creature enters with X +1/+1 counters on it.
//! This creature can't block.
//! This creature can't attack unless you pay {1} for each +1/+1 counter on it.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhyrexianMarauder
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::X,
        )),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::This),
            when: When::Never,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CombatCostOnBy(
                Objects::This,
                &Amount::Counters(Objects::This, CounterKind::PlusOne),
            ),
            when: When::AsUsual,
        }),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
