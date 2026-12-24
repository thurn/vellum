// Generated from the card store by `just card header`: notes go below the end marker.
//! Ranger en-Vec {1}{G}{W}
//! Creature — Human Soldier Archer Ranger, 2/2
//!
//! First strike
//! {G}: Regenerate this creature.
// End of the generated card header.
// Provisional (unread 3c5a9e2fd58b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RangerEnVec
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::activated(Cost::mana(mana("{G}"))).effect(&regenerate(this()))])
    .card();
