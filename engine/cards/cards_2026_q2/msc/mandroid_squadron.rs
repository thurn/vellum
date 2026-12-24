// Generated from the card store by `just card header`: notes go below the end marker.
//! Mandroid Squadron {1}{W}
//! Artifact Creature — Human Soldier, 0/4
//!
//! When this creature enters, you gain 2 life.
// End of the generated card header.
// Provisional (unread 6e50bc74394b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MandroidSquadron
    .abilities(&[when_enters(&gain_life(you(), 2))])
    .card();
