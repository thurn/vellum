// Generated from the card store by `just card header`: notes go below the end marker.
//! Drawn from Dreams {2}{U}{U}
//! Sorcery
//!
//! Look at the top seven cards of your library. Put two of them into your hand and the rest on the
//! bottom of your library in a random order.
// End of the generated card header.
// Phase draft 0442ef9efcd0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DrawnFromDreams
    .abilities(&[Ability::spell().effect(&dig(you(), 7, taken_into_hand(2), LibraryOrder::Random))])
    .card();
