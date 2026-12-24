// Generated from the card store by `just card header`: notes go below the end marker.
//! Leveler {5}
//! Artifact Creature — Juggernaut, 10/10
//!
//! When this creature enters, exile all cards from your library.
// End of the generated card header.
// Provisional (unread 61a9c92c0e51, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Leveler
    .abilities(&[when_enters(&exile(library_of(&Players::You)))])
    .card();
