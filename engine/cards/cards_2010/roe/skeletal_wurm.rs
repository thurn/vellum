// Generated from the card store by `just card header`: notes go below the end marker.
//! Skeletal Wurm {7}{B}
//! Creature — Skeleton Wurm, 7/6
//!
//! {B}: Regenerate this creature.
// End of the generated card header.
// Provisional (unread cee4ad13c9bd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkeletalWurm
    .abilities(&[Ability::activated(Cost::mana(mana("{B}"))).effect(&regenerate(this()))])
    .card();
