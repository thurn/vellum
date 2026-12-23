// Generated from the card store by `just card header`: notes go below the end marker.
//! Pendulum of Patterns {2}
//! Artifact
//!
//! When this artifact enters, you gain 3 life.
//! {5}, {T}, Sacrifice this artifact: Draw a card.
// End of the generated card header.
// Phase draft 0970c86802f4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PendulumOfPatterns
    .abilities(&[
        when_enters(&gain_life(you(), 3)),
        Ability::activated(Cost::of(mana("{5}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .effect(&draw(you(), 1)),
    ])
    .card();
