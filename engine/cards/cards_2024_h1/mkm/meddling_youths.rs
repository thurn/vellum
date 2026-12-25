// Generated from the card store by `just card header`: notes go below the end marker.
//! Meddling Youths {3}{R}{W}
//! Creature — Human Detective, 4/5
//!
//! Haste
//! Whenever you attack with three or more creatures, investigate. (Create a Clue token. It's an
//! artifact with "{2}, Sacrifice this token: Draw a card.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::investigate;

pub static CARD: CardDef = Printed::MeddlingYouths
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::triggered(&Trigger::attack_with(
        Players::You,
        creature(),
        Declared::at_least(3),
    ))
    .effect(&investigate())])
    .card()
    .creating(&[&crate::tokens::CLUE]);
