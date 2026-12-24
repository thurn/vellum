// Generated from the card store by `just card header`: notes go below the end marker.
//! Marhault Elsdragon {3}{R}{R}{G}
//! Legendary Creature — Elf Warrior, 4/6
//!
//! Rampage 1 (Whenever this creature becomes blocked, it gets +1/+1 until end of turn for each
//! creature blocking it beyond the first.)
// End of the generated card header.
// Provisional (unread ce5c99d17e2a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MarhaultElsdragon
    .abilities(&[Ability::rampage(1)])
    .card();
