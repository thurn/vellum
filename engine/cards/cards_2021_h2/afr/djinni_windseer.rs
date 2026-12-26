// Generated from the card store by `just card header`: notes go below the end marker.
//! Djinni Windseer {3}{U}
//! Creature — Djinn, 3/3
//!
//! Flying
//! When this creature enters, roll a d20.
//! 1—9 | Scry 1.
//! 10—19 | Scry 2.
//! 20 | Scry 3.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DjinniWindseer
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&Effect::roll_d(
        20,
        &[
            row(1, 9, &[scry(you(), 1)]),
            row(10, 19, &[scry(you(), 2)]),
            row(20, 20, &[scry(you(), 3)]),
        ],
    ))])
    .card();
