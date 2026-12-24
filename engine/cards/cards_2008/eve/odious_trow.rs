// Generated from the card store by `just card header`: notes go below the end marker.
//! Odious Trow {B/G}
//! Creature — Troll, 1/1
//!
//! {1}{B/G}: Regenerate this creature.
// End of the generated card header.
// Provisional (unread c0fe19a112a9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OdiousTrow
    .abilities(&[Ability::activated(Cost::mana(mana("{B/G}{1}"))).effect(&regenerate(this()))])
    .card();
