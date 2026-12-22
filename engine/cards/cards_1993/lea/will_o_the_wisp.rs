// Generated from the card store by `just card header`: notes go below the end marker.
//! Will-o'-the-Wisp {B}
//! Creature — Spirit, 0/1
//!
//! Flying (This creature can't be blocked except by creatures with flying or reach.)
//! {B}: Regenerate this creature. (The next time this creature would be destroyed this turn,
//! instead tap it, remove it from combat, and heal all damage on it.)
// End of the generated card header.
// Phase draft 0fbf82bff22b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WillOTheWisp
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{B}"))).effect(&regenerate(this()))])
    .card();
