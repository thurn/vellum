// Generated from the card store by `just card header`: notes go below the end marker.
//! Hollowborn Barghest {5}{B}{B}
//! Creature — Demon Dog, 7/6
//!
//! At the beginning of your upkeep, if you have no cards in hand, each opponent loses 2 life.
//! At the beginning of each opponent's upkeep, if that player has no cards in hand, they lose 2
//! life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HollowbornBarghest
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&Condition::Compare(
                Amount::Count(&hand_of(&Players::You)),
                Comparison::Equal,
                Amount::Fixed(0),
            ))
            .effect(&lose_life(each_opponent(), 2)),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachOpponent))
            .only_if(&Condition::Compare(
                Amount::Count(&hand_of(&Players::ThatPlayer)),
                Comparison::Equal,
                Amount::Fixed(0),
            ))
            .effect(&lose_life(that_player(), 2)),
    ])
    .card();
