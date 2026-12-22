// Generated from the card store by `just card header`: notes go below the end marker.
//! Ignite the Beacon {4}{W}
//! Instant
//!
//! Search your library for up to two planeswalker cards, reveal them, put them into your hand, then
//! shuffle.
// End of the generated card header.
// Phase draft 58828bbcb36d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IgniteTheBeacon
    .abilities(&[Ability::spell().effect(&Effect::Search {
        player: Players::You,
        filter: Filter::Types(Types::PLANESWALKER),
        count: Amount::Fixed(2),
        found: Found::RevealToHand,
    })])
    .card();
