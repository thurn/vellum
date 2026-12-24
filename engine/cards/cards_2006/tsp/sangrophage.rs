// Generated from the card store by `just card header`: notes go below the end marker.
//! Sangrophage {B}{B}
//! Creature — Zombie, 3/3
//!
//! At the beginning of your upkeep, tap this creature unless you pay 2 life.
// End of the generated card header.
// Provisional (unread d1a0cf5416e3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Sangrophage
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&unless(
            &Effect::Tap(this()),
            you(),
            Cost::of_parts(&[CostPart::Life(2)]),
        )),
    ])
    .card();
