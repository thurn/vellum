// Generated from the card store by `just card header`: notes go below the end marker.
//! Bribe Taker {5}{G}
//! Creature — Rhino Warrior, 6/6
//!
//! Trample
//! When this creature enters, for each kind of counter on permanents you control, you may put your
//! choice of a +1/+1 counter or a counter of that kind on this creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BribeTaker
    .keywords(Keywords::TRAMPLE)
    .abilities(&[when_enters(&may_put_each_kind_or(
        permanents(yours()),
        this(),
        CounterKind::PlusOne,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
