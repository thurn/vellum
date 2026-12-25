// Generated from the card store by `just card header`: notes go below the end marker.
//! Eloise, Nephalia Sleuth {3}{U}{B}
//! Legendary Creature — Human Rogue, 4/4
//!
//! Whenever another creature you control dies, investigate. (Create a Clue token. It's an artifact
//! with "{2}, Sacrifice this token: Draw a card.")
//! Whenever you sacrifice a token, surveil 1. (Look at the top card of your library. You may put
//! that card into your graveyard.)
// End of the generated card header.
// Provisional (unread 161f1b28a15f, proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::investigate;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::EloiseNephaliaSleuth
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&investigate()),
        Ability::triggered(
            &const { Trigger::sacrifices(Players::You, vellum_card::Subject::A(Filter::Token)) },
        )
        .effect(&surveil(you(), 1)),
    ])
    .card()
    .creating(&[&crate::tokens::CLUE]);
