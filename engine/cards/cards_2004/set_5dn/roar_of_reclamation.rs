// Generated from the card store by `just card header`: notes go below the end marker.
//! Roar of Reclamation {5}{W}{W}
//! Sorcery
//!
//! Each player returns all artifact cards from their graveyard to the battlefield.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RoarOfReclamation
    .abilities(&[
        Ability::spell().effect(&Effect::OwnersPut(&return_to_battlefield(cards_in(
            Zone::Graveyard,
            &each_player(),
            Filter::Types(Types::ARTIFACT),
        )))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
