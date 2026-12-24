// Generated from the card store by `just card header`: notes go below the end marker.
//! Drowned {1}{U}
//! Creature — Zombie, 1/1
//!
//! {B}: Regenerate this creature.
// End of the generated card header.
// Provisional (unread 13e5464dfa94, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Drowned
    .abilities(&[Ability::activated(Cost::mana(mana("{B}"))).effect(&regenerate(this()))])
    .card();
