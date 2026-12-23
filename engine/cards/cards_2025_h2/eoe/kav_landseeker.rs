// Generated from the card store by `just card header`: notes go below the end marker.
//! Kav Landseeker {3}{R}
//! Creature — Kavu Soldier, 4/3
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! When this creature enters, create a Lander token. At the beginning of the end step on your next
//! turn, sacrifice that token. (It's an artifact with "{2}, {T}, Sacrifice this token: Search your
//! library for a basic land card, put it onto the battlefield tapped, then shuffle.")
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::LANDER;

pub static CARD: CardDef = Printed::KavLandseeker
    .keywords(Keywords::MENACE)
    .abilities(&[
        when_enters(&sequence(&[
            create_tokens(you(), &LANDER, 1),
            delay_with(1, those()),
        ])),
        Ability::triggered(&Trigger::your_next_turn_step(TurnStep::End))
            .effect(&sacrifice(carried_objects_you_control())),
    ])
    .card()
    .creating(&[&LANDER]);
