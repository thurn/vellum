// Generated from the card store by `just card header`: notes go below the end marker.
//! Sacred Boon {1}{W}
//! Instant
//!
//! Prevent the next 3 damage that would be dealt to target creature this turn. At the beginning of
//! the next end step, put a +0/+1 counter on that creature for each 1 damage prevented this way.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SacredBoon
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&prevent_next_to_target_then(3, 1)),
        Ability::replacing(&Replacement::IF_PREVENTED).effect(&delay_prevented(2)),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&counters_for_prevented(CounterKind::PlusZeroPlusOne)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
