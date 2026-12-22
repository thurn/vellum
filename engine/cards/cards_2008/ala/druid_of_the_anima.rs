// Generated from the card store by `just card header`: notes go below the end marker.
//! Druid of the Anima {1}{G}
//! Creature — Elf Druid, 1/1
//!
//! {T}: Add {R}, {G}, or {W}.
// End of the generated card header.
// Phase draft 4ea79dea9d39: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DruidOfTheAnima
    .abilities(&[Ability::tap_for_mana(ManaSet {
        colors: 0b01_1001,
        amount: 1,
    })])
    .card();
