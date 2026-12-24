// Generated from the card store by `just card header`: notes go below the end marker.
//! Queen's Agent {5}{B}
//! Creature — Vampire Scout, 3/3
//!
//! Lifelink
//! When this creature enters, it explores. (Reveal the top card of your library. Put that card into
//! your hand if it's a land. Otherwise, put a +1/+1 counter on this creature, then put the card
//! back or put it into your graveyard.)
// End of the generated card header.
// Provisional (unread 8432a97f3ff3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::QueensAgent
    .keywords(Keywords::LIFELINK)
    .abilities(&[when_enters(&explore(this()))])
    .card();
