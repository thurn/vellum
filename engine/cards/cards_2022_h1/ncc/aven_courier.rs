// Generated from the card store by `just card header`: notes go below the end marker.
//! Aven Courier {1}{U}
//! Creature — Bird Advisor, 1/1
//!
//! Flying
//! Whenever this creature attacks, choose a counter on a permanent you control. Put a counter of
//! that kind on target permanent you control if it doesn't have a counter of that kind on it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AvenCourier
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(&TargetSpec::permanent(yours()))
        .effect(&put_chosen_kind_if_absent(permanents(yours()), target()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
