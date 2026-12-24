// Generated from the card store by `just card header`: notes go below the end marker.
//! Sanguine Guard {1}{B}{B}
//! Creature — Phyrexian Zombie Knight, 2/2
//!
//! First strike
//! {1}{B}: Regenerate this creature.
// End of the generated card header.
// Provisional (unread 5d0c90de699f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SanguineGuard
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{B}"))).effect(&regenerate(this()))])
    .card();
