// Generated from the card store by `just card header`: notes go below the end marker.
//! Carnophage {B}
//! Creature — Zombie, 2/2
//!
//! At the beginning of your upkeep, tap this creature unless you pay 1 life.
// End of the generated card header.
// Phase draft a115d8c90793: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Carnophage
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&unless(
            &Effect::Tap(this()),
            you(),
            Cost::of_parts(&[CostPart::Life(1)]),
        )),
    ])
    .card();
