// Generated from the card store by `just card header`: notes go below the end marker.
//! Fleeting Flight {W}
//! Instant
//!
//! Put a +1/+1 counter on target creature. It gains flying until end of turn. Prevent all combat
//! damage that would be dealt to it this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FleetingFlight
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 1),
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::FLYING)],
                Duration::EndOfTurn,
            ),
            prevent_all_combat_damage(target(), PreventSide::To),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
