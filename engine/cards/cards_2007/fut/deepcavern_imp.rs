// Generated from the card store by `just card header`: notes go below the end marker.
//! Deepcavern Imp {2}{B}
//! Creature — Imp Rebel, 2/2
//!
//! Flying, haste
//! Echo—Discard a card. (At the beginning of your upkeep, if this came under your control since the
//! beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeepcavernImp
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[Ability::echo_cost(Cost::of_parts(&[CostPart::discard(
        Filter::Any,
    )]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
