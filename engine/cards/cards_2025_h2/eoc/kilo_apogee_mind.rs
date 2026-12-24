// Generated from the card store by `just card header`: notes go below the end marker.
//! Kilo, Apogee Mind {U}{R}{W}
//! Legendary Artifact Creature — Robot Artificer, 3/3
//!
//! Haste
//! Whenever Kilo becomes tapped, proliferate. (Choose any number of permanents and/or players, then
//! give each another counter of each kind already there.)
// End of the generated card header.
// Provisional (unread a1bf88ebd05a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KiloApogeeMind
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::triggered(&Trigger::BECOMES_TAPPED).effect(&Effect::Proliferate)])
    .card();
