// Generated from the card store by `just card header`: notes go below the end marker.
//! Sinuous Benthisaur {5}{U}
//! Creature — Dinosaur, 4/4
//!
//! When this creature enters, look at the top X cards of your library, where X is the number of
//! Caves you control plus the number of Cave cards in your graveyard. Put two of those cards into
//! your hand and the rest on the bottom of your library in a random order.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "The number of Caves you control plus the number of Cave cards in your graveyard".
const CAVES: Amount = Amount::Sum(
    &Amount::Count(&permanents(Filter::All(&[
        Filter::Subtype(Subtype::Cave),
        yours(),
    ]))),
    &Amount::Count(&cards_in(
        Zone::Graveyard,
        &Players::You,
        Filter::Subtype(Subtype::Cave),
    )),
);

pub static CARD: CardDef = Printed::SinuousBenthisaur
    .abilities(&[when_enters(&dig_up_to_top(
        you(),
        CAVES,
        taken_into_hand(2),
        0,
        LibraryRest::Bottom(LibraryOrder::Random),
    ))])
    .card();
