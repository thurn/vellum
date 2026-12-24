// Generated from the card store by `just card header`: notes go below the end marker.
//! Staunch Defenders {3}{W}{W}
//! Creature — Human Soldier, 3/4
//!
//! When this creature enters, you gain 4 life.
// End of the generated card header.
// Provisional (unread 8598a3c9f725, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StaunchDefenders
    .abilities(&[when_enters(&gain_life(you(), 4))])
    .card();
