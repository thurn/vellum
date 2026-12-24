// Generated from the card store by `just card header`: notes go below the end marker.
//! Noggle Ransacker {2}{U/R}
//! Creature — Noggle Rogue, 2/1
//!
//! When this creature enters, each player draws two cards, then discards a card at random.
// End of the generated card header.
// Provisional (unread 44ebe5b2b813, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NoggleRansacker
    .abilities(&[when_enters(&sequence(&[
        draw(each_player(), 2),
        discard_at_random(each_player(), Amount::Fixed(1)),
    ]))])
    .card();
