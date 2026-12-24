// Generated from the card store by `just card header`: notes go below the end marker.
//! Sandskitter Outrider {3}{B}
//! Creature — Goblin Soldier, 2/1
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! When this creature enters, it endures 2. (Put two +1/+1 counters on it or create a 2/2 white
//! Spirit creature token.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{ENDURING_SPIRIT, endure};

pub static CARD: CardDef = Printed::SandskitterOutrider
    .keywords(Keywords::MENACE)
    .abilities(&[when_enters(&Effect::Keyword(&endure(
        this(),
        Amount::Fixed(2),
    )))])
    .card()
    .creating(&[&ENDURING_SPIRIT]);
