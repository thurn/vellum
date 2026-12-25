// Generated from the card store by `just card header`: notes go below the end marker.
//! Garrulous Sycophant {2}{B}
//! Creature — Human Advisor, 1/4
//!
//! At the beginning of your end step, if you're the monarch, each opponent loses 1 life and you
//! gain 1 life.
// End of the generated card header.
// Provisional (unread e77e6b2a3e8d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GarrulousSycophant
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Holds(Players::You, PlayerDesignation::Monarch))
            .joined(&[vellum_card::Join::And])
            .effect(&sequence(&[
                lose_life(each_opponent(), 1),
                gain_life(you(), 1),
            ])),
    ])
    .card();
