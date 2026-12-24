// Generated from the card store by `just card header`: notes go below the end marker.
//! Time Walk {1}{U}
//! Sorcery
//!
//! Take an extra turn after this one.
// End of the generated card header.
// Provisional (unread 4f18bdc44669, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TimeWalk
    .abilities(&[Ability::spell().effect(&extra_turn(you()))])
    .card();
