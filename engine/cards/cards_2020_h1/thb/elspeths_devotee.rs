// Generated from the card store by `just card header`: notes go below the end marker.
//! Elspeth's Devotee {2}{W}{W}
//! Creature — Human Soldier, 3/3
//!
//! When this creature enters, you may search your library and/or graveyard for a card named
//! Elspeth, Undaunted Hero, reveal it, and put it into your hand. If you search your library this
//! way, shuffle.
// End of the generated card header.
// Provisional (unread 5fedf170a8df, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElspethsDevotee
    .abilities(&[when_enters(&may(
        you(),
        &Effect::SearchZones {
            searcher: Players::You,
            owner: &Players::You,
            zones: &[Zone::Library, Zone::Graveyard],
            filter: Filter::Named("Elspeth, Undaunted Hero"),
            count: Amount::Fixed(1),
            found: Found::RevealToHand,
            either: true,
        },
    ))])
    .wordings(&[Wording::of(0).joined(&[Join::And, Join::And])])
    .card();
