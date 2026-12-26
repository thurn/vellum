// Generated from the card store by `just card header`: notes go below the end marker.
//! Momentum Rumbler {3}{R}
//! Creature — Dinosaur, 3/3
//!
//! Whenever this creature attacks, if it doesn't have first strike, put a first strike counter on
//! it.
//! Whenever this creature attacks, if it has first strike, it gains double strike until end of
//! turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const HAS_FIRST_STRIKE: Condition =
    Condition::Is(this(), Filter::Keywords(Keywords::FIRST_STRIKE));

pub static CARD: CardDef = Printed::MomentumRumbler
    .abilities(&[
        whenever_attacks(&add_counters(this(), CounterKind::FirstStrike, 1))
            .only_if(&Condition::Not(&HAS_FIRST_STRIKE)),
        whenever_attacks(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
            Duration::EndOfTurn,
        ))
        .only_if(&HAS_FIRST_STRIKE),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
