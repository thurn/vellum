// Generated from the card store by `just card header`: notes go below the end marker.
//! Serpent Warrior {2}{B}
//! Creature — Snake Warrior, 3/3
//!
//! When this creature enters, you lose 3 life.
// End of the generated card header.
// Provisional (unread e3ee9e2deb05, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SerpentWarrior
    .abilities(&[when_enters(&lose_life(you(), 3))])
    .card();
