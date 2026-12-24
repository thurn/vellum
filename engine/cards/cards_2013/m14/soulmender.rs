// Generated from the card store by `just card header`: notes go below the end marker.
//! Soulmender {W}
//! Creature — Human Cleric, 1/1
//!
//! {T}: You gain 1 life.
// End of the generated card header.
// Provisional (unread d231c8ed48a7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Soulmender
    .abilities(&[Ability::activated(Cost::TAP).effect(&gain_life(you(), 1))])
    .card();
