// Generated from the card store by `just card header`: notes go below the end marker.
//! Undercity Troll {1}{G}
//! Creature — Troll, 2/2
//!
//! Renown 1 (When this creature deals combat damage to a player, if it isn't renowned, put a +1/+1
//! counter on it and it becomes renowned.)
//! {2}{G}: Regenerate this creature. (The next time this creature would be destroyed this turn,
//! instead tap it, remove it from combat, and heal all damage on it.)
// End of the generated card header.
// Phase draft fd3159cfd02a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UndercityTroll
    .abilities(&[
        Ability::renown(1),
        Ability::activated(Cost::mana(mana("{2}{G}"))).effect(&regenerate(this())),
    ])
    .card();
