// Generated from the card store by `just card header`: notes go below the end marker.
//! Tavern Ruffian {3}{R}
//! Creature — Human Warrior Werewolf, 2/5
//!
//! Daybound (If a player casts no spells during their own turn, it becomes night next turn.)
//!
//! Tavern Smasher
//! Creature — Werewolf, 6/5
//!
//! Nightbound (If a player casts at least two spells during their own turn, it becomes day next
//! turn.)
// End of the generated card header.
// Phase draft 78630c5d5ba9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::TavernRuffian,
    PrintedShape::TavernRuffian,
    &[
        Printed::TavernRuffian.abilities(&[Ability::daybound()]),
        Printed::TavernSmasher.abilities(&[Ability::nightbound()]),
    ],
);
