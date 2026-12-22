// Generated from the card store by `just card header`: notes go below the end marker.
//! Vug Lizard {1}{R}{R}
//! Creature — Lizard, 3/4
//!
//! Mountainwalk (This creature can't be blocked as long as defending player controls a Mountain.)
//! Echo {1}{R}{R} (At the beginning of your upkeep, if this came under your control since the
//! beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
// End of the generated card header.
// Phase draft 955068bf172b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VugLizard
    .keywords(Keywords::MOUNTAINWALK)
    .abilities(&[Ability::echo(mana("{1}{R}{R}"))])
    .card();
