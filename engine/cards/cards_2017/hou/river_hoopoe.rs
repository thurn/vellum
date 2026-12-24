// Generated from the card store by `just card header`: notes go below the end marker.
//! River Hoopoe {G}{U}
//! Creature — Bird, 1/3
//!
//! Flying
//! {3}{G}{U}: You gain 2 life and draw a card.
// End of the generated card header.
// Provisional (unread 3100f502efda, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RiverHoopoe
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{3}{G}{U}")))
        .effect(&sequence(&[gain_life(you(), 2), draw(you(), 1)]))])
    .card();
