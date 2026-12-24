// Generated from the card store by `just card header`: notes go below the end marker.
//! Carrion Wall {1}{B}{B}
//! Creature — Wall, 3/2
//!
//! Defender (This creature can't attack.)
//! {1}{B}: Regenerate this creature.
// End of the generated card header.
// Provisional (unread 503849d9be4f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CarrionWall
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{B}"))).effect(&regenerate(this()))])
    .card();
