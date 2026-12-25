// Generated from the card store by `just card header`: notes go below the end marker.
//! Test of Endurance {2}{W}{W}
//! Enchantment
//!
//! At the beginning of your upkeep, if you have 50 or more life, you win the game.
// End of the generated card header.
// Provisional (unread 165fc462624c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TestOfEndurance
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&Condition::Compare(
                Amount::Life(Players::You),
                Comparison::AtLeast,
                Amount::Fixed(50),
            ))
            .effect(&win_game(you())),
    ])
    .card();
