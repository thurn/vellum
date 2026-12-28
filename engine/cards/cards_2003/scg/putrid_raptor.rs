// Generated from the card store by `just card header`: notes go below the end marker.
//! Putrid Raptor {4}{B}{B}
//! Creature — Zombie Dinosaur Beast, 4/4
//!
//! Morph—Discard a Zombie card. (You may cast this card face down as a 2/2 creature for {3}. Turn
//! it face up any time for its morph cost.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PutridRaptor
    .casting(&[CastingOption::Morph(Cost::of_parts(&[CostPart::discard(
        Filter::Subtype(Subtype::Zombie),
    )]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
