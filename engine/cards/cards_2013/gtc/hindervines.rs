// Generated from the card store by `just card header`: notes go below the end marker.
//! Hindervines {2}{G}
//! Instant
//!
//! Prevent all combat damage that would be dealt this turn by creatures with no +1/+1 counters on
//! them.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Hindervines
    .abilities(&[Ability::spell().effect(&prevent_damage(
        Recipients::Permanents(permanents(Filter::All(&[
            creature(),
            Filter::Not(&Filter::WithCounter(Some(CounterKind::PlusOne))),
        ]))),
        Prevention::All,
        None,
        PreventSide::By,
        true,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
