// Generated from the card store by `just card header`: notes go below the end marker.
//! Deanna Troi, Psychic Counsel {1}{W}
//! Legendary Creature — Betazoid Human Advisor, 2/2
//!
//! Other creatures you control enter with an additional +1/+1 counter on them.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeannaTroiPsychicCounsel
    .abilities(&[Ability::replacing(
        &Replacement::others_enter_with_counters(
            &Filter::All(&[creature(), yours()]),
            CounterKind::PlusOne,
            &Amount::Fixed(1),
        ),
    )])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
