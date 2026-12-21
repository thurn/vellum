// Generated from the card store by `just card header`: notes go below the end marker.
//! Avaricious Dragon {2}{R}{R}
//! Creature — Dragon, 4/4
//!
//! Flying
//! At the beginning of your draw step, draw an additional card.
//! At the beginning of your end step, discard your hand.
// End of the generated card header.
// Phase draft 10648757b0b9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AvariciousDragon
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Draw, Players::You)).effect(&draw(you(), 1)),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&Effect::Discard {
            player: you(),
            count: Amount::Count(&hand_of(&Players::You)),
        }),
    ])
    .card();
