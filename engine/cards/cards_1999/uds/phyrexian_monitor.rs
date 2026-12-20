// Generated from the card store by `just card header`: notes go below the end marker.
//! Phyrexian Monitor {3}{B}
//! Creature — Phyrexian Skeleton, 2/2
//!
//! {B}: Regenerate this creature.
// End of the generated card header.
// Phase draft ebb59ae90326: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhyrexianMonitor
    .abilities(&[Ability::activated(Cost::mana(mana("{B}"))).effect(&regenerate(this()))])
    .card();
