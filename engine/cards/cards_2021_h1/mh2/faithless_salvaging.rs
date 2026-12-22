// Generated from the card store by `just card header`: notes go below the end marker.
//! Faithless Salvaging {1}{R}
//! Instant
//!
//! Discard a card, then draw a card.
//! Rebound (If you cast this spell from your hand, exile it as it resolves. At the beginning of
//! your next upkeep, you may cast this card from exile without paying its mana cost.)
// End of the generated card header.
// Phase draft 53962ce9a615: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FaithlessSalvaging
    .abilities(&[
        Ability::spell().effect(&sequence(&[discard(you(), 1), draw(you(), 1)])),
        Ability::rebound(),
    ])
    .card();
