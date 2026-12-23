// Generated from the card store by `just card header`: notes go below the end marker.
//! Fire Nation Raider {3}{R}
//! Creature — Human Soldier, 4/2
//!
//! Raid — When this creature enters, if you attacked this turn, create a Clue token. (It's an
//! artifact with "{2}, Sacrifice this token: Draw a card.")
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

use crate::tokens::CLUE;

pub static CARD: CardDef = Printed::FireNationRaider
    .abilities(&[
        when_enters(&create_tokens(you(), &CLUE, 1)).only_if(&Condition::AttackedThisTurn(you()))
    ])
    .card()
    .creating(&[&CLUE]);
