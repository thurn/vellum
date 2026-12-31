// Generated from the card store by `just card header`: notes go below the end marker.
//! Withdraw {U}{U}
//! Instant
//!
//! Return target creature to its owner's hand. Then return another target creature to its owner's
//! hand unless its controller pays {1}.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::Withdraw
    .abilities(&[Ability::spell()
        .targeting(&[TargetSpec::creature(), TargetSpec::creature().distinct()])
        .effect(&sequence(&[
            return_to_hand(target()),
            unless_pays(
                &return_to_hand(nth_target(1)),
                Players::ControllerOf(nth_target(1)),
                mana("{1}"),
            ),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::StopThen])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
