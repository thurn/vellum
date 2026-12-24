// Generated from the card store by `just card header`: notes go below the end marker.
//! Cao Ren, Wei Commander {2}{B}{B}
//! Legendary Creature — Human Soldier Warrior, 3/3
//!
//! Horsemanship (This creature can't be blocked except by creatures with horsemanship.)
//! When Cao Ren enters, you lose 3 life.
// End of the generated card header.
// Provisional (unread 6e534271daa5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CaoRenWeiCommander
    .keywords(Keywords::HORSEMANSHIP)
    .abilities(&[when_enters(&lose_life(you(), 3))])
    .card();
