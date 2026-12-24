// Generated from the card store by `just card header`: notes go below the end marker.
//! Pharika's Disciple {3}{G}
//! Creature — Centaur Warrior, 2/3
//!
//! Deathtouch (Any amount of damage this deals to a creature is enough to destroy it.)
//! Renown 1 (When this creature deals combat damage to a player, if it isn't renowned, put a +1/+1
//! counter on it and it becomes renowned.)
// End of the generated card header.
// Provisional (unread 63e6ffb9066b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PharikasDisciple
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[Ability::renown(1)])
    .card();
