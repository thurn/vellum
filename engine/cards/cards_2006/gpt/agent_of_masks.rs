// Generated from the card store by `just card header`: notes go below the end marker.
//! Agent of Masks {3}{W}{B}
//! Creature — Human Advisor, 2/3
//!
//! At the beginning of your upkeep, each opponent loses 1 life. You gain life equal to the life
//! lost this way.
// End of the generated card header.
// Provisional (unread 66a4364a8085, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AgentOfMasks
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            lose_life(each_opponent(), 1),
            Effect::GainLife {
                player: you(),
                amount: Amount::ThatMany,
            },
        ])),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card();
