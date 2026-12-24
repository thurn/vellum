// Generated from the card store by `just card header`: notes go below the end marker.
//! Carnophage {B}
//! Creature — Zombie, 2/2
//!
//! At the beginning of your upkeep, tap this creature unless you pay 1 life.
// End of the generated card header.
// Provisional (unread a115d8c90793, rulings, ui): `just set debt` says what is left to settle.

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
