// Generated from the card store by `just card header`: notes go below the end marker.
//! Surveilling Sprite {1}{U}
//! Creature — Faerie Rogue, 1/1
//!
//! Flying
//! When this creature dies, you may draw a card.
// End of the generated card header.
// Provisional (unread e06e9d9e38a4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SurveillingSprite
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&may(you(), &draw(you(), 1)))])
    .card();
