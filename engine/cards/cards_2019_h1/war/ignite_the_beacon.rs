// Generated from the card store by `just card header`: notes go below the end marker.
//! Ignite the Beacon {4}{W}
//! Instant
//!
//! Search your library for up to two planeswalker cards, reveal them, put them into your hand, then
//! shuffle.
// End of the generated card header.
// Provisional (unread 58828bbcb36d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IgniteTheBeacon
    .abilities(&[Ability::spell().effect(&Effect::Search {
        player: Players::You,
        filter: Filter::Types(Types::PLANESWALKER),
        count: Amount::Fixed(2),
        found: Found::RevealToHand,
    })])
    .card();
