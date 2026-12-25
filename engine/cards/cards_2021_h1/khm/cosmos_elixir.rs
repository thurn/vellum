// Generated from the card store by `just card header`: notes go below the end marker.
//! Cosmos Elixir {4}
//! Artifact
//!
//! At the beginning of your end step, draw a card if your life total is greater than your starting
//! life total. Otherwise, you gain 2 life.
// End of the generated card header.
// Provisional (unread c5db9fc1b375, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CosmosElixir
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&if_else(
            Condition::Compare(
                Amount::Life(Players::You),
                Comparison::MoreThan,
                Amount::StartingLife(Players::You),
            ),
            &draw(you(), 1),
            &gain_life(you(), 2),
        )),
    ])
    .card();
