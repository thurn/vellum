// Generated from the card store by `just card header`: notes go below the end marker.
//! Bulwark Giant {5}{W}
//! Creature — Giant Soldier, 3/6
//!
//! When this creature enters, you gain 5 life.
// End of the generated card header.
// Provisional (unread f72450f9fb61, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BulwarkGiant
    .abilities(&[when_enters(&gain_life(you(), 5))])
    .card();
