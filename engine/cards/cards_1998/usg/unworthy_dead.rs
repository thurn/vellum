// Generated from the card store by `just card header`: notes go below the end marker.
//! Unworthy Dead {1}{B}
//! Creature — Phyrexian Skeleton, 1/1
//!
//! {B}: Regenerate this creature.
// End of the generated card header.
// Phase draft 86fee13fe731: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnworthyDead
    .abilities(&[Ability::activated(Cost::mana(mana("{B}"))).effect(&regenerate(this()))])
    .card();
