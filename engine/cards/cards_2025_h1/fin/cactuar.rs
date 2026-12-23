// Generated from the card store by `just card header`: notes go below the end marker.
//! Cactuar {G}
//! Creature — Plant, 3/3
//!
//! Trample
//! At the beginning of your end step, if this creature didn't enter the battlefield this turn,
//! return it to its owner's hand.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Cactuar
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Not(&Condition::EnteredThisTurn(Objects::This)))
            .effect(&return_to_hand(this())),
    ])
    .card();
