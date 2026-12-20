// Generated from the card store by `just card header`: notes go below the end marker.
//! Eyetwitch {B}
//! Creature — Eye Bat, 1/1
//!
//! Flying
//! When this creature dies, learn. (You may reveal a Lesson card you own from outside the game and
//! put it into your hand, or discard a card to draw a card.)
// End of the generated card header.
// Phase draft da3b3a88fff3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Eyetwitch
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&learn())])
    .card();
