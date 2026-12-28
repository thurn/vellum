// Generated from the card store by `just card header`: notes go below the end marker.
//! Raven Guild Initiate {2}{U}
//! Creature — Human Wizard, 1/4
//!
//! Morph—Return a Bird you control to its owner's hand. (You may cast this card face down as a 2/2
//! creature for {3}. Turn it face up any time for its morph cost.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RavenGuildInitiate
    .casting(&[CastingOption::Morph(Cost::of_parts(&[
        CostPart::return_to_hand(Filter::Subtype(Subtype::Bird)),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
