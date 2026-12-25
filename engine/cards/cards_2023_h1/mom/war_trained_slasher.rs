// Generated from the card store by `just card header`: notes go below the end marker.
//! War-Trained Slasher {3}{R}
//! Creature — Wolverine Dinosaur, 4/3
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! Whenever this creature attacks a battle, double its power until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WarTrainedSlasher
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS_A_BATTLE).effect(&modify(
            this(),
            &[Modification::MultiplyPt {
                factor: 2,
                power: true,
                toughness: false,
            }],
            Duration::EndOfTurn,
        )),
    ])
    .card();
