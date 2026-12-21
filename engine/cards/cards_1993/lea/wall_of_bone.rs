// Generated from the card store by `just card header`: notes go below the end marker.
//! Wall of Bone {2}{B}
//! Creature — Skeleton Wall, 1/4
//!
//! Defender (This creature can't attack.)
//! {B}: Regenerate this creature. (The next time this creature would be destroyed this turn,
//! instead tap it, remove it from combat, and heal all damage on it.)
// End of the generated card header.
// Phase draft 1d378270c503: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WallOfBone
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::activated(Cost::mana(mana("{B}"))).effect(&regenerate(this()))])
    .card();
