// Generated from the card store by `just card header`: notes go below the end marker.
//! Chorus of the Conclave {4}{G}{G}{W}{W}
//! Legendary Creature — Dryad, 3/8
//!
//! Forestwalk (This creature can't be blocked as long as defending player controls a Forest.)
//! As an additional cost to cast creature spells, you may pay any amount of mana. If you do, that
//! creature enters with that many additional +1/+1 counters on it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChorusOfTheConclave
    .keywords(Keywords::FORESTWALK)
    .abilities(&[Ability::rule_change(&RuleChange::pay_more_for_counters(
        creature(),
        CounterKind::PlusOne,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
