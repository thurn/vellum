// Generated from the card store by `just card header`: notes go below the end marker.
//! Agent 13, Sharon Carter {2}{W}
//! Legendary Creature — Human Spy Hero, 3/2
//!
//! Whenever a creature you control attacks alone, investigate. (Create a Clue token. It's an
//! artifact with "{2}, Sacrifice this token: Draw a card.")
// End of the generated card header.
// Provisional (unread 8751794e04ca, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::investigate;
const TRIGGER_0: Trigger = Trigger::attacks_alone(
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
    Players::You,
);

pub static CARD: CardDef = Printed::Agent13SharonCarter
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&investigate())])
    .card()
    .creating(&[&crate::tokens::CLUE]);
