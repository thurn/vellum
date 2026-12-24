// Generated from the card store by `just card header`: notes go below the end marker.
//! Hound of Griselbrand {2}{R}{R}
//! Creature — Elemental Dog, 2/2
//!
//! Double strike
//! Undying (When this creature dies, if it had no +1/+1 counters on it, return it to the
//! battlefield under its owner's control with a +1/+1 counter on it.)
// End of the generated card header.
// Provisional (unread b004cc5c0165, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HoundOfGriselbrand
    .keywords(Keywords::DOUBLE_STRIKE)
    .abilities(&[Ability::undying()])
    .card();
