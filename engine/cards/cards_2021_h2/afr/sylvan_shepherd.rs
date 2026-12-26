// Generated from the card store by `just card header`: notes go below the end marker.
//! Sylvan Shepherd {2}{G}
//! Creature — Human Druid, 2/3
//!
//! Vigilance
//! Whenever this creature attacks, roll a d20.
//! 1—9 | You gain 1 life.
//! 10—19 | You gain 2 life.
//! 20 | You gain 5 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SylvanShepherd
    .keywords(Keywords::VIGILANCE)
    .abilities(&[whenever_attacks(&Effect::roll_d(
        20,
        &[
            row(1, 9, &[gain_life(you(), 1)]),
            row(10, 19, &[gain_life(you(), 2)]),
            row(20, 20, &[gain_life(you(), 5)]),
        ],
    ))])
    .card();
