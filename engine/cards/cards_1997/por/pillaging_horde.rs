// Generated from the card store by `just card header`: notes go below the end marker.
//! Pillaging Horde {2}{R}{R}
//! Creature — Human Barbarian, 5/5
//!
//! When this creature enters, sacrifice it unless you discard a card at random.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PillagingHorde
    .abilities(&[when_enters(&unless(
        &sacrifice(this()),
        you(),
        Cost::of(ManaCost::NONE, &[CostPart::DiscardAtRandom(1)]),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
