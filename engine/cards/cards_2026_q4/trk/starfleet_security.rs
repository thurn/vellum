// Generated from the card store by `just card header`: notes go below the end marker.
//! Starfleet Security {R}
//! Creature — Human Officer, 1/1
//!
//! Haste
//! When this creature dies during your turn, investigate. (Create a Clue token. It's an artifact
//! with "{2}, Sacrifice this token: Draw a card.")
// End of the generated card header.
// Provisional (unread b8f3581759aa, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::investigate;

pub static CARD: CardDef = Printed::StarfleetSecurity
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .triggers_while(&Condition::TurnOf(Players::You))
        .effect(&investigate())])
    .card()
    .creating(&[&crate::tokens::CLUE]);
