// Generated from the card store by `just card header`: notes go below the end marker.
//! Dogged Pursuit {3}{B}
//! Enchantment
//!
//! At the beginning of your end step, each opponent loses 1 life and you gain 1 life.
// End of the generated card header.
// Provisional (unread 6589f3608571, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DoggedPursuit
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&sequence(&[
            lose_life(each_opponent(), 1),
            gain_life(you(), 1),
        ])),
    ])
    .card();
