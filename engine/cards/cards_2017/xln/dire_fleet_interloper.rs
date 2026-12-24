// Generated from the card store by `just card header`: notes go below the end marker.
//! Dire Fleet Interloper {3}{B}
//! Creature — Human Pirate, 2/2
//!
//! Menace
//! When this creature enters, it explores. (Reveal the top card of your library. Put that card into
//! your hand if it's a land. Otherwise, put a +1/+1 counter on this creature, then put the card
//! back or put it into your graveyard.)
// End of the generated card header.
// Provisional (unread 63f4b1d104b9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DireFleetInterloper
    .keywords(Keywords::MENACE)
    .abilities(&[when_enters(&explore(this()))])
    .card();
