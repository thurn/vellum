// Generated from the card store by `just card header`: notes go below the end marker.
//! Cyclopean Mummy {1}{B}
//! Creature — Zombie, 2/1
//!
//! When this creature dies, exile it.
// End of the generated card header.
// Provisional (unread 74d546b1405b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CyclopeanMummy
    .abilities(&[
        Ability::triggered(&Trigger::DIES).effect(&exile(Objects::TriggeredOnIn(Zone::Graveyard)))
    ])
    .card();
