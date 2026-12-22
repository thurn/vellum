// Generated from the card store by `just card header`: notes go below the end marker.
//! Fountain of Renewal {1}
//! Artifact
//!
//! At the beginning of your upkeep, you gain 1 life.
//! {3}, Sacrifice this artifact: Draw a card.
// End of the generated card header.
// Phase draft ee6fba28a7a7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FountainOfRenewal
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&gain_life(you(), 1)),
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::SACRIFICE])).effect(&draw(you(), 1)),
    ])
    .card();
