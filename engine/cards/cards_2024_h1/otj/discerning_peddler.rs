// Generated from the card store by `just card header`: notes go below the end marker.
//! Discerning Peddler {1}{R}
//! Creature — Human Rogue, 2/2
//!
//! When this creature enters, you may discard a card. If you do, draw a card.
// End of the generated card header.
// Phase draft 8e1c65743ca7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DiscerningPeddler
    .abilities(&[when_enters(&sequence(&[
        may(you(), &discard(you(), 1)),
        if_then(Condition::Did, &draw(you(), 1)),
    ]))])
    .card();
