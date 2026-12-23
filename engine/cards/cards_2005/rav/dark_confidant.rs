// Generated from the card store by `just card header`: notes go below the end marker.
//! Dark Confidant {1}{B}
//! Creature — Human Wizard, 2/1
//!
//! At the beginning of your upkeep, reveal the top card of your library and put that card into your
//! hand. You lose life equal to its mana value.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DarkConfidant
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            reveal(top_of_library(&you(), 1)),
            return_to_hand(those()),
            Effect::LoseLife {
                player: you(),
                amount: Amount::ManaValue(those()),
            },
        ])),
    ])
    .card();
