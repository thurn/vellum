// Generated from the card store by `just card header`: notes go below the end marker.
//! Brazen Buccaneers {3}{R}
//! Creature — Human Pirate, 2/2
//!
//! Haste
//! When this creature enters, it explores. (Reveal the top card of your library. Put that card into
//! your hand if it's a land. Otherwise, put a +1/+1 counter on this creature, then put the card
//! back or put it into your graveyard.)
// End of the generated card header.
// Provisional (unread c4f1fa3d08e7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BrazenBuccaneers
    .keywords(Keywords::HASTE)
    .abilities(&[when_enters(&explore(this()))])
    .card();
