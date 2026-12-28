// Generated from the card store by `just card header`: notes go below the end marker.
//! Dryad Sophisticate {1}{G}
//! Creature — Dryad, 2/1
//!
//! Nonbasic landwalk (This creature can't be blocked as long as defending player controls a
//! nonbasic land.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NONBASIC_LAND: Filter = Filter::All(&[
    Filter::Types(Types::LAND),
    Filter::Not(&Filter::Supertypes(Supertypes::BASIC)),
]);

pub static CARD: CardDef = Printed::DryadSophisticate
    .abilities(&[Ability::rule_change(&blocked_by(
        Objects::This,
        BlockedBy::DefendingPlayerControls(&NONBASIC_LAND),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
