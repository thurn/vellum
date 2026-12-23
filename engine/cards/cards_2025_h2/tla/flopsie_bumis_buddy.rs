// Generated from the card store by `just card header`: notes go below the end marker.
//! Flopsie, Bumi's Buddy {4}{G}{G}
//! Legendary Creature — Ape Goat, 4/4
//!
//! When Flopsie enters, put a +1/+1 counter on each creature you control.
//! Each creature you control with power 4 or greater can't be blocked by more than one creature.
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlopsieBumisBuddy
    .abilities(&[
        when_enters(&add_counters(
            permanents(Filter::All(&[creature(), yours()])),
            CounterKind::PlusOne,
            1,
        )),
        Ability::rule_change(&blocked_by(
            permanents(Filter::All(&[creature(), yours(), power_at_least(4)])),
            BlockedBy::AtMost(1),
        )),
    ])
    .card();
