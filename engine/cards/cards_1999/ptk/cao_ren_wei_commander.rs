// Generated from the card store by `just card header`: notes go below the end marker.
//! Cao Ren, Wei Commander {2}{B}{B}
//! Legendary Creature — Human Soldier Warrior, 3/3
//!
//! Horsemanship (This creature can't be blocked except by creatures with horsemanship.)
//! When Cao Ren enters, you lose 3 life.
// End of the generated card header.
// Phase draft 6e534271daa5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CaoRenWeiCommander
    .keywords(Keywords::HORSEMANSHIP)
    .abilities(&[when_enters(&lose_life(you(), 3))])
    .card();
