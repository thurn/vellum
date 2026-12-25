// Generated from the card store by `just card header`: notes go below the end marker.
//! Jaded Analyst {1}{U}
//! Creature — Human Detective, 3/2
//!
//! Defender
//! Whenever you draw your second card each turn, this creature loses defender and gains vigilance
//! until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JadedAnalyst
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::triggered(&const { Trigger::draws_nth(Players::You, 2) }).effect(&modify(
            this(),
            &[
                Modification::LoseKeywords(Keywords::DEFENDER),
                Modification::AddKeywords(Keywords::VIGILANCE),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();
