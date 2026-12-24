// Generated from the card store by `just card header`: notes go below the end marker.
//! Discerning Peddler {1}{R}
//! Creature — Human Rogue, 2/2
//!
//! When this creature enters, you may discard a card. If you do, draw a card.
// End of the generated card header.
// Provisional (unread 8e1c65743ca7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DiscerningPeddler
    .abilities(&[when_enters(&sequence(&[
        may(you(), &discard(you(), 1)),
        if_then(Condition::Did, &draw(you(), 1)),
    ]))])
    .card();
