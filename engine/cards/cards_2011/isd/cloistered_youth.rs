// Generated from the card store by `just card header`: notes go below the end marker.
//! Cloistered Youth {1}{W}
//! Creature — Human, 1/1
//!
//! At the beginning of your upkeep, you may transform this creature.
//!
//! Unholy Fiend
//! Creature — Horror, 3/3
//!
//! At the beginning of your end step, you lose 1 life.
// End of the generated card header.
// Phase draft a1d5f4bc5ab5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::CloisteredYouth,
    PrintedShape::CloisteredYouth,
    &[
        Printed::CloisteredYouth.abilities(&[Ability::triggered(&Trigger::step(
            TurnStep::Upkeep,
            Players::You,
        ))
        .effect(&may(you(), &transform(this())))]),
        Printed::UnholyFiend.abilities(&[Ability::triggered(&Trigger::step(
            TurnStep::End,
            Players::You,
        ))
        .effect(&lose_life(you(), 1))]),
    ],
);
