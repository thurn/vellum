// Generated from the card store by `just card header`: notes go below the end marker.
//! Breakthrough {X}{U}
//! Sorcery
//!
//! Draw four cards, then choose X cards in your hand and discard the rest.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Breakthrough
    .abilities(&[Ability::spell().effect(&sequence(&[
        draw(you(), 4),
        keep_in_hand_and_discard_rest(you(), Amount::X),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new("X of 0 discards the whole hand")
        .battlefield(P0, &[Card::Island])
        .hand(P0, &[Card::Breakthrough, Card::Forest])
        .library(
            P0,
            &[Card::Island, Card::Island, Card::Island, Card::Island],
        )
        .actions(&[
            ME.casts(Card::Breakthrough),
            Resolve,
            ME.has_cards(Zone::Hand, 0),
            ME.has_cards(Zone::Graveyard, 6),
        ])];
}
