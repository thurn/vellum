// Generated from the card store by `just card header`: notes go below the end marker.
//! Brace for Impact {4}{W}
//! Instant
//!
//! Prevent all damage that would be dealt to target multicolored creature this turn. For each 1
//! damage prevented this way, put a +1/+1 counter on that creature.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BraceForImpact
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::All(&[
            Filter::Multicolored,
            creature(),
        ])))
        .effect(&prevent_all_damage_for_counters(
            target(),
            CounterKind::PlusOne,
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
