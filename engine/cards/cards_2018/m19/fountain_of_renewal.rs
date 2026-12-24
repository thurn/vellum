// Generated from the card store by `just card header`: notes go below the end marker.
//! Fountain of Renewal {1}
//! Artifact
//!
//! At the beginning of your upkeep, you gain 1 life.
//! {3}, Sacrifice this artifact: Draw a card.
// End of the generated card header.
// Provisional (unread ee6fba28a7a7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FountainOfRenewal
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&gain_life(you(), 1)),
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::SACRIFICE])).effect(&draw(you(), 1)),
    ])
    .card();
