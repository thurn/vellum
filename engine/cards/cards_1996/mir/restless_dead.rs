// Generated from the card store by `just card header`: notes go below the end marker.
//! Restless Dead {1}{B}
//! Creature — Skeleton, 1/1
//!
//! {B}: Regenerate this creature.
// End of the generated card header.
// Provisional (unread b5ceb330e7e5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RestlessDead
    .abilities(&[Ability::activated(Cost::mana(mana("{B}"))).effect(&regenerate(this()))])
    .card();
