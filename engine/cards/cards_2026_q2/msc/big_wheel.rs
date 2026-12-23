// Generated from the card store by `just card header`: notes go below the end marker.
//! Big Wheel {2}{R}
//! Artifact — Vehicle, 4/4
//!
//! Trample
//! When this Vehicle enters, you may discard a card. If you do, draw a card.
//! Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Phase draft 2c2a0b802146: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BigWheel
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        when_enters(&sequence(&[
            may(you(), &discard(you(), 1)),
            if_then(Condition::Did, &draw(you(), 1)),
        ])),
        Ability::crew(2),
    ])
    .card();
