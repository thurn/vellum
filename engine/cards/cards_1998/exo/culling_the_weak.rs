// Generated from the card store by `just card header`: notes go below the end marker.
//! Culling the Weak {B}
//! Instant
//!
//! As an additional cost to cast this spell, sacrifice a creature.
//! Add {B}{B}{B}{B}.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CullingTheWeak
    .additional_cost(&[CostPart::sacrifice(creature())])
    .abilities(&[Ability::spell().effect(&add_mana_of_kind(
        you(),
        ManaColor::Black,
        Amount::Fixed(4),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
