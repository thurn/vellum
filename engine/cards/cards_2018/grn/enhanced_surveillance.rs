// Generated from the card store by `just card header`: notes go below the end marker.
//! Enhanced Surveillance {1}{U}
//! Enchantment
//!
//! You may look at an additional two cards each time you surveil.
//! Exile this enchantment: Shuffle your graveyard into your library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EnhancedSurveillance
    .abilities(&[
        Ability::replacing(&Replacement::surveils_more(Players::You, 2)),
        Ability::activated(Cost::of(ManaCost::NONE, &[CostPart::EXILE]))
            .effect(&shuffle_into(you(), graveyard_of(&Players::You))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
