// Generated from the card store by `just card header`: notes go below the end marker.
//! Martyr for the Cause {1}{W}
//! Creature — Human Soldier, 2/2
//!
//! When this creature dies, proliferate. (Choose any number of permanents and/or players, then give
//! each another counter of each kind already there.)
// End of the generated card header.
// Provisional (unread b5e484d8a544, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MartyrForTheCause
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&Effect::Proliferate)])
    .card();
