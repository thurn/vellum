// Generated from the card store by `just card header`: notes go below the end marker.
//! Skeletal Wurm {7}{B}
//! Creature — Skeleton Wurm, 7/6
//!
//! {B}: Regenerate this creature.
// End of the generated card header.
// Phase draft cee4ad13c9bd: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkeletalWurm
    .abilities(&[Ability::activated(Cost::mana(mana("{B}"))).effect(&regenerate(this()))])
    .card();
