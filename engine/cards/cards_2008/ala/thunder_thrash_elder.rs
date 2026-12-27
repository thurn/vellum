// Generated from the card store by `just card header`: notes go below the end marker.
//! Thunder-Thrash Elder {2}{R}
//! Creature — Lizard Warrior, 1/1
//!
//! Devour 3 (As this creature enters, you may sacrifice any number of creatures. It enters with
//! three times that many +1/+1 counters on it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThunderThrashElder
    .abilities(&[Ability::devour(3)])
    .card();
