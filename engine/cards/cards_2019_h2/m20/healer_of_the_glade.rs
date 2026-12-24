// Generated from the card store by `just card header`: notes go below the end marker.
//! Healer of the Glade {G}
//! Creature — Elemental, 1/2
//!
//! When this creature enters, you gain 3 life.
// End of the generated card header.
// Provisional (unread 93a075f6b5bd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HealerOfTheGlade
    .abilities(&[when_enters(&gain_life(you(), 3))])
    .card();
