// Generated from the card store by `just card header`: notes go below the end marker.
//! Windgrace Acolyte {4}{B}
//! Creature — Cat Warrior, 3/2
//!
//! Flying
//! When this creature enters, mill three cards and you gain 3 life.
// End of the generated card header.
// Provisional (unread ed52eef26f49, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WindgraceAcolyte
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&sequence(&[
        mill(you(), 3),
        gain_life(you(), 3),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
