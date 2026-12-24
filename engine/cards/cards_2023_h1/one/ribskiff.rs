// Generated from the card store by `just card header`: notes go below the end marker.
//! Ribskiff {4}
//! Artifact — Vehicle, 4/4
//!
//! Toxic 2 (Players dealt combat damage by this creature also get two poison counters.)
//! When this Vehicle enters, draw a card.
//! Crew 3 (Tap any number of creatures you control with total power 3 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Provisional (unread 78f346a015a6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Ribskiff
    .abilities(&[
        Ability::toxic(2),
        when_enters(&draw(you(), 1)),
        Ability::crew(3),
    ])
    .card();
