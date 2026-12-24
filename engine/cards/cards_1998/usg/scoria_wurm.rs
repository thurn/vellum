// Generated from the card store by `just card header`: notes go below the end marker.
//! Scoria Wurm {4}{R}
//! Creature — Wurm, 7/7
//!
//! At the beginning of your upkeep, flip a coin. If you lose the flip, return this creature to its
//! owner's hand.
// End of the generated card header.
// Provisional (unread af88f5593813, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScoriaWurm
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            flip_coin(you()),
            if_then(if_you_lose_the_flip(), &return_to_hand(this())),
        ])),
    ])
    .card();
