// Generated from the card store by `just card header`: notes go below the end marker.
//! Marhault Elsdragon {3}{R}{R}{G}
//! Legendary Creature — Elf Warrior, 4/6
//!
//! Rampage 1 (Whenever this creature becomes blocked, it gets +1/+1 until end of turn for each
//! creature blocking it beyond the first.)
// End of the generated card header.
// Phase draft ce5c99d17e2a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MarhaultElsdragon
    .abilities(&[Ability::rampage(1)])
    .card();
