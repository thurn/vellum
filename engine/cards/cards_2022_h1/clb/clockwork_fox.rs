// Generated from the card store by `just card header`: notes go below the end marker.
//! Clockwork Fox {3}
//! Artifact Creature — Fox, 3/2
//!
//! When this creature leaves the battlefield, you draw two cards and each opponent draws a card.
// End of the generated card header.
// Phase draft 41b0d118f663: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ClockworkFox
    .abilities(&[Ability::triggered(&Trigger::LEAVES)
        .effect(&sequence(&[draw(you(), 2), draw(each_opponent(), 1)]))])
    .card();
