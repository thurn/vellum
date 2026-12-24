// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloodrage Vampire {2}{B}
//! Creature — Vampire, 3/1
//!
//! Bloodthirst 1 (If an opponent was dealt damage this turn, this creature enters with a +1/+1
//! counter on it.)
// End of the generated card header.
// Provisional (unread 3e1c621b46f1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodrageVampire
    .abilities(&[Ability::bloodthirst(1)])
    .card();
