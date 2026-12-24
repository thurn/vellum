// Generated from the card store by `just card header`: notes go below the end marker.
//! Walking Dead {1}{B}
//! Creature — Zombie, 1/1
//!
//! {B}: Regenerate this creature.
// End of the generated card header.
// Provisional (unread 530600f7772a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WalkingDead
    .abilities(&[Ability::activated(Cost::mana(mana("{B}"))).effect(&regenerate(this()))])
    .card();
