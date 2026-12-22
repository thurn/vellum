// Generated from the card store by `just card header`: notes go below the end marker.
//! Thunder-Thrash Elder {2}{R}
//! Creature — Lizard Warrior, 1/1
//!
//! Devour 3 (As this creature enters, you may sacrifice any number of creatures. It enters with
//! three times that many +1/+1 counters on it.)
// End of the generated card header.
// Phase draft 677b62c83782: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThunderThrashElder
    .abilities(&[Ability::devour(3)])
    .card();
