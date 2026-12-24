// Generated from the card store by `just card header`: notes go below the end marker.
//! Kitchen Finks {1}{G/W}{G/W}
//! Creature — Ouphe, 3/2
//!
//! When this creature enters, you gain 2 life.
//! Persist (When this creature dies, if it had no -1/-1 counters on it, return it to the
//! battlefield under its owner's control with a -1/-1 counter on it.)
// End of the generated card header.
// Provisional (unread dd6416638ab1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KitchenFinks
    .abilities(&[when_enters(&gain_life(you(), 2)), Ability::persist()])
    .card();
