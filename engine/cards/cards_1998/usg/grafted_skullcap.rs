// Generated from the card store by `just card header`: notes go below the end marker.
//! Grafted Skullcap {4}
//! Artifact
//!
//! At the beginning of your draw step, draw an additional card.
//! At the beginning of your end step, discard your hand.
// End of the generated card header.
// Provisional (unread 2f853d8bc9ee, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GraftedSkullcap
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Draw, Players::You)).effect(&draw(you(), 1)),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&Effect::Discard {
            player: you(),
            count: Amount::Count(&hand_of(&Players::You)),
        }),
    ])
    .card();
