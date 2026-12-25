// Generated from the card store by `just card header`: notes go below the end marker.
//! Kinjalli's Dawnrunner {2}{W}
//! Creature — Human Scout, 1/1
//!
//! Double strike
//! When this creature enters, it explores. (Reveal the top card of your library. Put that card into
//! your hand if it's a land. Otherwise, put a +1/+1 counter on this creature, then put the card
//! back or put it into your graveyard.)
// End of the generated card header.
// Provisional (unread 9f30294e88f0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KinjallisDawnrunner
    .keywords(Keywords::DOUBLE_STRIKE)
    .abilities(&[when_enters(&explore(this()))])
    .card();
