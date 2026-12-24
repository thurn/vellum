// Generated from the card store by `just card header`: notes go below the end marker.
//! Blistergrub {2}{B}
//! Creature — Phyrexian Horror, 2/2
//!
//! Swampwalk (This creature can't be blocked as long as defending player controls a Swamp.)
//! When this creature dies, each opponent loses 2 life.
// End of the generated card header.
// Phase draft 6ab0e956b103: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Blistergrub
    .keywords(Keywords::SWAMPWALK)
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&lose_life(each_opponent(), 2))])
    .card();
