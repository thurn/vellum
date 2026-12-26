// Generated from the card store by `just card header`: notes go below the end marker.
//! Splendid Reclamation {3}{G}
//! Sorcery
//!
//! Return all land cards from your graveyard to the battlefield tapped.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::SplendidReclamation
    .abilities(&[Ability::spell().effect(&put_onto_battlefield(&PutOnto {
        tapped: true,
        ..onto_battlefield(cards_in(
            Zone::Graveyard,
            &you(),
            Filter::Types(Types::LAND),
        ))
    }))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
