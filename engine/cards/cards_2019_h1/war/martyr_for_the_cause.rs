// Generated from the card store by `just card header`: notes go below the end marker.
//! Martyr for the Cause {1}{W}
//! Creature — Human Soldier, 2/2
//!
//! When this creature dies, proliferate. (Choose any number of permanents and/or players, then give
//! each another counter of each kind already there.)
// End of the generated card header.
// Phase draft b5e484d8a544: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MartyrForTheCause
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&Effect::Proliferate)])
    .card();
