// Generated from the card store by `just card header`: notes go below the end marker.
//! Troll Ascetic {1}{G}{G}
//! Creature — Troll Shaman, 3/2
//!
//! Hexproof (This creature can't be the target of spells or abilities your opponents control.)
//! {1}{G}: Regenerate this creature.
// End of the generated card header.
// Provisional (unread 2757944db423, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TrollAscetic
    .keywords(Keywords::HEXPROOF)
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{G}"))).effect(&regenerate(this()))])
    .card();
