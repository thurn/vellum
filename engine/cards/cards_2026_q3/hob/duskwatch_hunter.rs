// Generated from the card store by `just card header`: notes go below the end marker.
//! Duskwatch Hunter {2}{B/G}
//! Creature — Wolf, 3/1
//!
//! This creature can't be blocked by tokens.
//! When this creature enters, put a +1/+1 counter on target creature.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DuskwatchHunter
    .abilities(&[
        Ability::rule_change(&blocked_by(
            Objects::This,
            BlockedBy::Matching(&Filter::Token),
        )),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::creature())
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
