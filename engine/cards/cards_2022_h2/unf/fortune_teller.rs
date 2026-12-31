// Generated from the card store by `just card header`: notes go below the end marker.
//! Fortune Teller
//! Artifact — Attraction
//!
//! Visit — Scry 1.
// End of the generated card header.
// Provisional (proof, no-oracle, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FortuneTeller
    .abilities(&[visit(&scry(you(), 1))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TELLER: &str = Card::FortuneTeller;
    pub const SCENARIOS: &[Scenario] =
        &[Scenario::new("Fortune Teller scries a card to the bottom")
            .battlefield(P0, &[TELLER])
            .library(P0, &[Card::Forest, Card::Plains])
            .visits(P0, 6)
            .actions(&[
                Resolve,
                ME.picks_up_to(Card::Forest),
                advance_to(3, TurnStep::PrecombatMain),
                ME.has(Zone::Hand, Card::Plains, 1),
            ])];
}
