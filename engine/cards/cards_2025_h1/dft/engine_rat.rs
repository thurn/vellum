// Generated from the card store by `just card header`: notes go below the end marker.
//! Engine Rat {B}
//! Creature — Zombie Rat, 1/1
//!
//! Deathtouch
//! {5}{B}: Each opponent loses 2 life.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EngineRat
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{5}{B}"))).effect(&lose_life(each_opponent(), 2))
    ])
    .card();
