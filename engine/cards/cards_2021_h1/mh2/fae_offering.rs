// Generated from the card store by `just card header`: notes go below the end marker.
//! Fae Offering {2}{G}
//! Enchantment
//!
//! At the beginning of each end step, if you've cast both a creature spell and a noncreature spell
//! this turn, create a Clue token, a Food token, and a Treasure token.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{CLUE, FOOD, TREASURE};

pub static CARD: CardDef = Printed::FaeOffering
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .only_if(&Condition::All(&[
                Condition::CastSpellThisTurn(Players::You, &creature()),
                Condition::CastSpellThisTurn(Players::You, &noncreature()),
            ]))
            .effect(&sequence(&[
                create_tokens(you(), &CLUE, 1),
                create_tokens(you(), &FOOD, 1),
                create_tokens(you(), &TREASURE, 1),
            ])),
    ])
    .card()
    .creating(&[&CLUE, &FOOD, &TREASURE]);
