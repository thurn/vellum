// Generated from the card store by `just card header`: notes go below the end marker.
//! Living Wall {4}
//! Artifact Creature — Wall, 0/6
//!
//! Defender (This creature can't attack.)
//! {1}: Regenerate this creature.
// End of the generated card header.
// Provisional (unread 93c7e71170e5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LivingWall
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::activated(Cost::mana(mana("{1}"))).effect(&regenerate(this()))])
    .card();
