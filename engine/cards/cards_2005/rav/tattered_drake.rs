// Generated from the card store by `just card header`: notes go below the end marker.
//! Tattered Drake {4}{U}
//! Creature — Zombie Drake, 2/2
//!
//! Flying
//! {B}: Regenerate this creature.
// End of the generated card header.
// Provisional (unread fc68f67ad290, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TatteredDrake
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{B}"))).effect(&regenerate(this()))])
    .card();
