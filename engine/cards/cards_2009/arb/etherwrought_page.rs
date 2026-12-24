// Generated from the card store by `just card header`: notes go below the end marker.
//! Etherwrought Page {1}{W}{U}{B}
//! Artifact
//!
//! At the beginning of your upkeep, choose one —
//! • You gain 2 life.
//! • Surveil 1. (Look at the top card of your library. You may put that card into your graveyard.)
//! • Each opponent loses 1 life.
// End of the generated card header.
// Provisional (unread 8621b25a6e35, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EtherwroughtPage
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).choosing(
            &Modal::choose_one(&[
                Mode::new(&gain_life(you(), 2), &[]),
                Mode::new(&surveil(you(), 1), &[]),
                Mode::new(&lose_life(each_opponent(), 1), &[]),
            ]),
        ),
    ])
    .card();
