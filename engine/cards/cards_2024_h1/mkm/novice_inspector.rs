// Generated from the card store by `just card header`: notes go below the end marker.
//! Novice Inspector {W}
//! Creature — Human Detective, 1/2
//!
//! When this creature enters, investigate. (Create a Clue token. It's an artifact with "{2},
//! Sacrifice this token: Draw a card.")
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::investigate;

pub static CARD: CardDef = Printed::NoviceInspector
    .abilities(&[when_enters(&investigate())])
    .card()
    .creating(&[&crate::tokens::CLUE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;
    use crate::tokens::CLUE_TOKEN;

    const INSPECTOR: &str = Card::NoviceInspector;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new("investigate twice and sacrifice one Clue")
        .hand(P0, &[INSPECTOR, INSPECTOR])
        // With no response in hand, the opponent sees the draw before the recording stops.
        .hand(P1, &[Card::Mountain])
        .battlefield(P0, &[Card::Plains; 4])
        .library(P0, &[Card::Island, Card::Forest])
        .actions(&[
            ME.casts(INSPECTOR),
            Resolve,
            Resolve,
            ME.controls(CLUE_TOKEN, 1),
            ME.casts(INSPECTOR),
            Resolve,
            Resolve,
            ME.controls(CLUE_TOKEN, 2),
            ME.activates(CLUE_TOKEN, 0),
            ME.controls(CLUE_TOKEN, 1),
            ME.has_cards(Zone::Hand, 0),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
            ME.controls(INSPECTOR, 2),
            THEM.has_cards(Zone::Hand, 1),
        ])];
}
