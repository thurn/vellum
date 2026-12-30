// Generated from the card store by `just card header`: notes go below the end marker.
//! Quicksilver Wall {2}{U}
//! Creature — Wall, 1/6
//!
//! Defender (This creature can't attack.)
//! {4}: Return this creature to its owner's hand. Any player may activate this ability.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::QuicksilverWall
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::activated(Cost::mana(mana("{4}")))
        .any_player()
        .effect(&return_to_hand(this()))])
    .card();
