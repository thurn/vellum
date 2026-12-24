// Generated from the card store by `just card header`: notes go below the end marker.
//! War Oracle {2}{W}{W}
//! Creature — Human Cleric, 3/3
//!
//! Lifelink (Damage dealt by this creature also causes you to gain that much life.)
//! Renown 1 (When this creature deals combat damage to a player, if it isn't renowned, put a +1/+1
//! counter on it and it becomes renowned.)
// End of the generated card header.
// Provisional (unread b4961110558c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WarOracle
    .keywords(Keywords::LIFELINK)
    .abilities(&[Ability::renown(1)])
    .card();
