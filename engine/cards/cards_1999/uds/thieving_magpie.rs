// Generated from the card store by `just card header`: notes go below the end marker.
//! Thieving Magpie {2}{U}{U}
//! Creature — Bird, 1/3
//!
//! Flying (This creature can't be blocked except by creatures with flying or reach.)
//! Whenever this creature deals damage to an opponent, draw a card.
// End of the generated card header.
// Phase draft 4e32789910aa: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThievingMagpie
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::DEALS_DAMAGE_TO_AN_OPPONENT).effect(&draw(you(), 1))])
    .card();
