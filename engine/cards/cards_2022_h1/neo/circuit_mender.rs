// Generated from the card store by `just card header`: notes go below the end marker.
//! Circuit Mender {3}
//! Artifact Creature — Insect, 2/3
//!
//! When this creature enters, you gain 2 life.
//! When this creature leaves the battlefield, draw a card.
// End of the generated card header.
// Phase draft a9847f8ba3d3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CircuitMender
    .abilities(&[
        when_enters(&gain_life(you(), 2)),
        Ability::triggered(&Trigger::LEAVES).effect(&draw(you(), 1)),
    ])
    .card();
