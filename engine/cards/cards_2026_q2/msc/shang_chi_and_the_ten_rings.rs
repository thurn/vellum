// Generated from the card store by `just card header`: notes go below the end marker.
//! Shang-Chi and the Ten Rings {1}{W}{U}
//! Legendary Creature — Human Warrior Hero, 2/2
//!
//! First strike
//! Whenever you draw a card, put a +1/+1 counter on Shang-Chi.
//! When the tenth +1/+1 counter is put on Shang-Chi, you draw five cards and gain 5 life.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShangChiAndTheTenRings
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[
        Ability::triggered(&const { Trigger::draws(Players::You) }).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
        Ability::triggered(&Trigger::counter_threshold(
            CounterKind::PlusOne,
            10,
            vellum_card::Subject::This,
        ))
        .effect(&sequence(&[draw(you(), 5), gain_life(you(), 5)])),
    ])
    .card();
