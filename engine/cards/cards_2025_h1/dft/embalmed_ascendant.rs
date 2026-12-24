// Generated from the card store by `just card header`: notes go below the end marker.
//! Embalmed Ascendant {1}{W}{B}
//! Creature — Zombie, 1/2
//!
//! Start your engines! (If you have no speed, it starts at 1. It increases once on each of your
//! turns when an opponent loses life. Max speed is 4.)
//! When this creature enters, create a 2/2 black Zombie creature token.
//! Max speed — Whenever a creature you control dies, each opponent loses 1 life and you gain 1
//! life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static ZOMBIE: CardDef = Token::ZombieTokenB.card();

pub static CARD: CardDef = Printed::EmbalmedAscendant
    .abilities(&[
        Ability::start_your_engines(),
        when_enters(&create_tokens(you(), &ZOMBIE, 1)),
        Ability::max_speed(
            Ability::triggered(&Trigger::of(
                TriggerEvent::Dies,
                vellum_card::Subject::A(creature_you_control()),
            ))
            .effect(&sequence(&[
                lose_life(each_opponent(), 1),
                gain_life(you(), 1),
            ])),
        ),
    ])
    .card()
    .creating(&[&ZOMBIE]);
