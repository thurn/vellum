// Generated from the card store by `just card header`: notes go below the end marker.
//! Blightbelly Rat {1}{B}
//! Creature — Phyrexian Rat, 2/2
//!
//! Toxic 1 (Players dealt combat damage by this creature also get a poison counter.)
//! When this creature dies, proliferate. (Choose any number of permanents and/or players, then give
//! each another counter of each kind already there.)
// End of the generated card header.
// Provisional (unread 5836249fb2d9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlightbellyRat
    .abilities(&[
        Ability::toxic(1),
        Ability::triggered(&Trigger::DIES).effect(&Effect::Proliferate),
    ])
    .card();
