// Generated from the card store by `just card header`: notes go below the end marker.
//! Mold Adder {G}
//! Creature — Fungus Snake, 1/1
//!
//! Whenever an opponent casts a blue or black spell, you may put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoldAdder
    .abilities(&[Ability::triggered(
        &const {
            Trigger::casts(
                Players::EachOpponent,
                Filter::Colors(Colors::BLUE.union(Colors::BLACK)),
            )
        },
    )
    .effect(&may(you(), &add_counters(this(), CounterKind::PlusOne, 1)))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
