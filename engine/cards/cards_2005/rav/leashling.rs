// Generated from the card store by `just card header`: notes go below the end marker.
//! Leashling {6}
//! Artifact Creature — Dog, 3/3
//!
//! Put a card from your hand on top of your library: Return this creature to its owner's hand.
// End of the generated card header.
// Provisional (no-oracle, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Leashling
    .abilities(&[Ability::activated(Cost::of(
        ManaCost::NONE,
        &[CostPart::put_on_top(Filter::Any)],
    ))
    .effect(&return_to_hand(this()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
