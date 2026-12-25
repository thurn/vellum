// Generated from the card store by `just card header`: notes go below the end marker.
//! Niambi, Faithful Healer {1}{W}{U}
//! Legendary Creature — Human Cleric, 2/2
//!
//! When Niambi enters, you may search your library and/or graveyard for a card named Teferi,
//! Timebender, reveal it, and put it into your hand. If you search your library this way, shuffle.
// End of the generated card header.
// Provisional (unread 2d1f35c0d228, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NiambiFaithfulHealer
    .abilities(&[when_enters(&may(
        you(),
        &Effect::SearchZones {
            searcher: Players::You,
            owner: &Players::You,
            zones: &[Zone::Library, Zone::Graveyard],
            filter: Filter::Named("Teferi, Timebender"),
            count: Amount::Fixed(1),
            found: Found::RevealToHand,
            either: true,
        },
    ))])
    .wordings(&[Wording::of(0).joined(&[Join::And, Join::And])])
    .card();
