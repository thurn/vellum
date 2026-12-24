// Generated from the card store by `just card header`: notes go below the end marker.
//! Akroan Sergeant {2}{R}
//! Creature — Human Soldier, 2/2
//!
//! First strike (This creature deals combat damage before creatures without first strike.)
//! Renown 1 (When this creature deals combat damage to a player, if it isn't renowned, put a +1/+1
//! counter on it and it becomes renowned.)
// End of the generated card header.
// Provisional (unread 88ca2fdcac2f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AkroanSergeant
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::renown(1)])
    .card();
