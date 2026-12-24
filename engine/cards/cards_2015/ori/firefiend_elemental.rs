// Generated from the card store by `just card header`: notes go below the end marker.
//! Firefiend Elemental {3}{R}
//! Creature — Elemental, 3/2
//!
//! Haste (This creature can attack and {T} as soon as it comes under your control.)
//! Renown 1 (When this creature deals combat damage to a player, if it isn't renowned, put a +1/+1
//! counter on it and it becomes renowned.)
// End of the generated card header.
// Provisional (unread 238c45b83f74, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FirefiendElemental
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::renown(1)])
    .card();
