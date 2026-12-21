// Generated from the card store by `just card header`: notes go below the end marker.
//! Surveilling Sprite {1}{U}
//! Creature — Faerie Rogue, 1/1
//!
//! Flying
//! When this creature dies, you may draw a card.
// End of the generated card header.
// Phase draft e06e9d9e38a4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SurveillingSprite
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&may(you(), &draw(you(), 1)))])
    .card();
