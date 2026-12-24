// Generated from the card store by `just card header`: notes go below the end marker.
//! Vug Lizard {1}{R}{R}
//! Creature — Lizard, 3/4
//!
//! Mountainwalk (This creature can't be blocked as long as defending player controls a Mountain.)
//! Echo {1}{R}{R} (At the beginning of your upkeep, if this came under your control since the
//! beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
// End of the generated card header.
// Provisional (unread 955068bf172b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VugLizard
    .keywords(Keywords::MOUNTAINWALK)
    .abilities(&[Ability::echo(mana("{1}{R}{R}"))])
    .card();
