// Generated from the card store by `just card header`: notes go below the end marker.
//! Homicide Investigator {1}{B}
//! Creature — Human Detective, 2/2
//!
//! Whenever one or more nontoken creatures you control die, investigate. This ability triggers only
//! once each turn. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a
//! card.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::investigate;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
    ])),
)
.batched();

pub static CARD: CardDef = Printed::HomicideInvestigator
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .triggers_once_each_turn()
        .effect(&investigate())])
    .card()
    .creating(&[&crate::tokens::CLUE]);
