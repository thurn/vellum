// Generated from the card store by `just card header`: notes go below the end marker.
//! River Hoopoe {G}{U}
//! Creature — Bird, 1/3
//!
//! Flying
//! {3}{G}{U}: You gain 2 life and draw a card.
// End of the generated card header.
// Phase draft 3100f502efda: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RiverHoopoe
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{3}{G}{U}")))
        .effect(&sequence(&[gain_life(you(), 2), draw(you(), 1)]))])
    .card();
