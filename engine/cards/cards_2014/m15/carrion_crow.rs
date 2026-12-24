// Generated from the card store by `just card header`: notes go below the end marker.
//! Carrion Crow {2}{B}
//! Creature — Zombie Bird, 2/2
//!
//! Flying (This creature can't be blocked except by creatures with flying or reach.)
//! This creature enters tapped.
// End of the generated card header.
// Provisional (unread dab3684725ad, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CarrionCrow
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::replacing(&Replacement::ENTERS_TAPPED)])
    .card();
