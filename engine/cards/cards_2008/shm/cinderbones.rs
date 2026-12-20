// Generated from the card store by `just card header`: notes go below the end marker.
//! Cinderbones {2}{B}
//! Creature — Elemental Skeleton, 1/1
//!
//! Wither (This deals damage to creatures in the form of -1/-1 counters.)
//! {1}{B}: Regenerate this creature.
// End of the generated card header.
// Phase draft aaa220294601: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Cinderbones
    .keywords(Keywords::WITHER)
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{B}"))).effect(&regenerate(this()))])
    .card();
