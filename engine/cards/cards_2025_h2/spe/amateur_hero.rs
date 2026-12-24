// Generated from the card store by `just card header`: notes go below the end marker.
//! Amateur Hero {2}{W}
//! Creature — Human Hero, 3/3
//!
//! When this creature enters, you gain 2 life.
// End of the generated card header.
// Provisional (unread d91d5351e83c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AmateurHero
    .abilities(&[when_enters(&gain_life(you(), 2))])
    .card();
