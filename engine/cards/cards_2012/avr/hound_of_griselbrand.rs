// Generated from the card store by `just card header`: notes go below the end marker.
//! Hound of Griselbrand {2}{R}{R}
//! Creature — Elemental Dog, 2/2
//!
//! Double strike
//! Undying (When this creature dies, if it had no +1/+1 counters on it, return it to the
//! battlefield under its owner's control with a +1/+1 counter on it.)
// End of the generated card header.
// Phase draft b004cc5c0165: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HoundOfGriselbrand
    .keywords(Keywords::DOUBLE_STRIKE)
    .abilities(&[Ability::undying()])
    .card();
