// Generated from the card store by `just card header`: notes go below the end marker.
//! Biogenic Upgrade {4}{G}{G}
//! Sorcery
//!
//! Distribute three +1/+1 counters among one, two, or three target creatures, then double the
//! number of +1/+1 counters on each of those creatures.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BiogenicUpgrade
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(creature()).range(1, 3))
        .effect(&sequence(&[
            distribute_counters(CounterKind::PlusOne, 3),
            double_counters(target(), CounterKind::PlusOne),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
