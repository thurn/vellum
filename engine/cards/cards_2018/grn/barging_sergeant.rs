// Generated from the card store by `just card header`: notes go below the end marker.
//! Barging Sergeant {4}{R}
//! Creature — Minotaur Soldier, 4/2
//!
//! Haste
//! Mentor (Whenever this creature attacks, put a +1/+1 counter on target attacking creature with
//! lesser power.)
// End of the generated card header.
// Provisional (unread c545c101a31e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BargingSergeant
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::mentor()])
    .card();
