// Generated from the card store by `just card header`: notes go below the end marker.
//! Lu Xun, Scholar General {2}{U}{U}
//! Legendary Creature — Human Soldier, 1/3
//!
//! Horsemanship (This creature can't be blocked except by creatures with horsemanship.)
//! Whenever Lu Xun deals damage to an opponent, you may draw a card.
// End of the generated card header.
// Phase draft 36e0a31ee487: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LuXunScholarGeneral
    .keywords(Keywords::HORSEMANSHIP)
    .abilities(&[Ability::triggered(&Trigger::DEALS_DAMAGE_TO_AN_OPPONENT)
        .effect(&may(you(), &draw(you(), 1)))])
    .card();
