// Generated from the card store by `just card header`: notes go below the end marker.
//! Perrie, the Pulverizer {1}{G}{W}{U}
//! Legendary Creature — Rhino Soldier, 3/3
//!
//! When Perrie enters, put a shield counter on target creature. (If it would be dealt damage or
//! destroyed, remove a shield counter from it instead.)
//! Whenever Perrie attacks, target creature you control gains trample and gets +X/+X until end of
//! turn, where X is the number of different kinds of counters among permanents you control.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PerrieThePulverizer
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature())
        .effect(&add_counters(target(), CounterKind::Shield, 1))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
