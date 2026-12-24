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
// Provisional (unread a1d5f4bc5ab5, rulings, ui): `just set debt` says what is left to settle.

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
