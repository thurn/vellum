// Generated from the card store by `just card header`: notes go below the end marker.
//! Risen Necroregent {4}{B}
//! Creature — Zombie Cat Knight, 5/4
//!
//! Start your engines! (If you have no speed, it starts at 1. It increases once on each of your
//! turns when an opponent loses life. Max speed is 4.)
//! Max speed — At the beginning of your end step, create a 2/2 black Zombie creature token.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static ZOMBIE: CardDef = Token::ZombieTokenB.card();

pub static CARD: CardDef =
    Printed::RisenNecroregent
        .abilities(&[
            Ability::start_your_engines(),
            Ability::max_speed(
                Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
                    .effect(&create_tokens(you(), &ZOMBIE, 1)),
            ),
        ])
        .card()
        .creating(&[&ZOMBIE]);
