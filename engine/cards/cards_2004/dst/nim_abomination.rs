// Generated from the card store by `just card header`: notes go below the end marker.
//! Nim Abomination {2}{B}
//! Creature — Zombie, 3/4
//!
//! At the beginning of your end step, if this creature is untapped, you lose 3 life.
// End of the generated card header.
// Phase draft 7473e0b7ab6f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NimAbomination
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Is(this(), Filter::Not(&Filter::Tapped)))
            .effect(&lose_life(you(), 3)),
    ])
    .card();
