// Generated from the card store by `just card header`: notes go below the end marker.
//! Koma's Faithful {2}{B}
//! Creature — Elf Cleric, 3/1
//!
//! Lifelink (Damage dealt by this creature also causes you to gain that much life.)
//! When this creature dies, each player mills three cards. (They each put the top three cards of
//! their library into their graveyard.)
// End of the generated card header.
// Phase draft 4420058bc3ef: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KomasFaithful
    .keywords(Keywords::LIFELINK)
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&mill(each_player(), 3))])
    .card();
