// Generated from the card store by `just card header`: notes go below the end marker.
//! Pawn of Ulamog {1}{B}{B}
//! Creature — Vampire Shaman, 2/2
//!
//! Whenever this creature or another nontoken creature you control dies, you may create a 0/1
//! colorless Eldrazi Spawn creature token. It has "Sacrifice this token: Add {C}."
// End of the generated card header.
// Provisional (unread 3c1ea64cc2ff, proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::ELDRAZI_SPAWN;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::PawnOfUlamog
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .effect(&may(you(), &create_tokens(you(), &ELDRAZI_SPAWN, 1)))])
    .card()
    .creating(&[&ELDRAZI_SPAWN]);
