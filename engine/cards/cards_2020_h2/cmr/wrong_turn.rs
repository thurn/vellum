// Generated from the card store by `just card header`: notes go below the end marker.
//! Wrong Turn {2}{U}
//! Instant
//!
//! Target opponent gains control of target creature. (If an attacking or blocking creature changes
//! controllers, it's removed from combat.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WrongTurn
    .abilities(&[Ability::spell()
        .targeting(&[TargetSpec::opponent(), TargetSpec::creature()])
        .effect(&modify(
            nth_target(1),
            &[Modification::ControlBy(&target_player())],
            Duration::Indefinite,
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
