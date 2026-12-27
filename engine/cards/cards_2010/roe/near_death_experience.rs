// Generated from the card store by `just card header`: notes go below the end marker.
//! Near-Death Experience {2}{W}{W}{W}
//! Enchantment
//!
//! At the beginning of your upkeep, if you have exactly 1 life, you win the game.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NearDeathExperience
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&Condition::Compare(
                Amount::Life(Players::You),
                Comparison::Equal,
                Amount::Fixed(1),
            ))
            .effect(&win_game(you())),
    ])
    .card();
