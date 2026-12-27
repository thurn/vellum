// Generated from the card store by `just card header`: notes go below the end marker.
//! Hotheaded Giant {3}{R}
//! Creature — Giant Warrior, 4/4
//!
//! Haste
//! This creature enters with two -1/-1 counters on it unless you've cast another red spell this
//! turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HotheadedGiant
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::replacing(&Replacement::enters_with_counters(
        CounterKind::MinusOne,
        &Amount::Fixed(2),
    ))
    .only_if(&Condition::Not(&Condition::CastAnother(&Filter::Colors(
        Colors::RED,
    ))))])
    .card();
