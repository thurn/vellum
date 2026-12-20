// Generated from the card store by `just card header`: notes go below the end marker.
//! Pelakka Wurm {4}{G}{G}{G}
//! Creature — Wurm, 7/7
//!
//! Trample (This creature can deal excess combat damage to the player or planeswalker it's
//! attacking.)
//! When this creature enters, you gain 7 life.
//! When this creature dies, draw a card.
// End of the generated card header.
// Phase draft 77ffff32cb88: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PelakkaWurm
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        when_enters(&gain_life(you(), 7)),
        Ability::triggered(&Trigger::DIES).effect(&draw(you(), 1)),
    ])
    .card();
