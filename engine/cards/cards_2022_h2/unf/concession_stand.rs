// Generated from the card store by `just card header`: notes go below the end marker.
//! Concession Stand
//! Artifact — Attraction
//!
//! Visit — Create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this artifact: You gain
//! 3 life.")
// End of the generated card header.
// Provisional (proof, no-oracle, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

pub static CARD: CardDef = Printed::ConcessionStand
    .abilities(&[visit(&create_tokens(you(), &FOOD, 1))])
    .card()
    .creating(&[&FOOD]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const STAND: &str = Card::ConcessionStand;
    const FOOD: &str = "Food Token";

    pub const SCENARIOS: &[Scenario] = &[Scenario::new("Concession Stand makes a Food")
        .battlefield(P0, &[STAND])
        .visits(P0, 6)
        .actions(&[Resolve, ME.controls(FOOD, 1)])];
}
