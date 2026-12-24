// Generated from the card store by `just card header`: notes go below the end marker.
//! The Speed Demon {3}{B}{B}
//! Legendary Creature — Demon, 5/5
//!
//! Flying, trample
//! Start your engines! (If you have no speed, it starts at 1. It increases once on each of your
//! turns when an opponent loses life. Max speed is 4.)
//! At the beginning of your end step, you draw X cards and lose X life, where X is your speed.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheSpeedDemon
    .keywords(Keywords::FLYING.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::start_your_engines(),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&sequence(&[
            Effect::Draw {
                player: you(),
                count: Amount::Speed(Players::You),
            },
            Effect::LoseLife {
                player: you(),
                amount: Amount::Speed(Players::You),
            },
        ])),
    ])
    .card();
