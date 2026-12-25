// Generated from the card store by `just card header`: notes go below the end marker.
//! Thorn of the Black Rose {3}{B}
//! Creature — Human Assassin, 1/3
//!
//! Deathtouch
//! When this creature enters, you become the monarch.
// End of the generated card header.
// Provisional (unread c67bbee03f7e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThornOfTheBlackRose
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[when_enters(&become_monarch(you()))])
    .card()
    .creating(&[&crate::designations::THE_MONARCH]);
