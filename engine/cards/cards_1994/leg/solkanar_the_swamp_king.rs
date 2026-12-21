// Generated from the card store by `just card header`: notes go below the end marker.
//! Sol'kanar the Swamp King {2}{U}{B}{R}
//! Legendary Creature — Demon, 5/5
//!
//! Swampwalk (This creature can't be blocked as long as defending player controls a Swamp.)
//! Whenever a player casts a black spell, you gain 1 life.
// End of the generated card header.
// Phase draft e3797fac99d2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SolkanarTheSwampKing
    .keywords(Keywords::SWAMPWALK)
    .abilities(&[Ability::triggered(&Trigger::casts(
        each_player(),
        Filter::Colors(Colors::BLACK),
    ))
    .effect(&gain_life(you(), 1))])
    .card();
