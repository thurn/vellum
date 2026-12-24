// Generated from the card store by `just card header`: notes go below the end marker.
//! Run Away Together {1}{U}
//! Instant
//!
//! Choose two target creatures controlled by different players. Return those creatures to their
//! owners' hands.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RunAwayTogether
    .abilities(&[Ability::spell()
        .target(
            &TargetSpec::exactly(2, TargetKind::Permanent, creature())
                .different(Quality::Controller),
        )
        .effect(&return_to_hand(target()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
