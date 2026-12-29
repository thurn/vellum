// Generated from the card store by `just card header`: notes go below the end marker.
//! Lord Jyscal Guado {1}{W}
//! Legendary Creature — Spirit Cleric, 2/1
//!
//! Flying
//! At the beginning of each end step, if you put a counter on a creature this turn, investigate.
//! (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::investigate;

static A_CREATURE: Filter = creature();

pub static CARD: CardDef = Printed::LordJyscalGuado
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .only_if(&Condition::PutCounterOnThisTurn(Players::You, &A_CREATURE))
            .effect(&investigate()),
    ])
    .card()
    .creating(&[&crate::tokens::CLUE]);
