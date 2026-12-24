// Generated from the card store by `just card header`: notes go below the end marker.
//! Koala-Sheep {2}{W}
//! Creature — Bear Sheep, 3/2
//!
//! When this creature enters, you gain 3 life.
// End of the generated card header.
// Provisional (unread 576f171449cb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KoalaSheep
    .abilities(&[when_enters(&gain_life(you(), 3))])
    .card();
