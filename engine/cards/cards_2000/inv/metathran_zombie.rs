// Generated from the card store by `just card header`: notes go below the end marker.
//! Metathran Zombie {1}{U}
//! Creature — Metathran Zombie, 1/1
//!
//! {B}: Regenerate this creature.
// End of the generated card header.
// Provisional (unread a8f4d1faa32e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MetathranZombie
    .abilities(&[Ability::activated(Cost::mana(mana("{B}"))).effect(&regenerate(this()))])
    .card();
