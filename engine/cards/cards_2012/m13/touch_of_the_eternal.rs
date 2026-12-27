// Generated from the card store by `just card header`: notes go below the end marker.
//! Touch of the Eternal {5}{W}{W}
//! Enchantment
//!
//! At the beginning of your upkeep, count the number of permanents you control. Your life total
//! becomes that number.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TouchOfTheEternal
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&set_life(
            you(),
            Amount::Count(&permanents(Filter::Whose(&Players::You))),
        )),
    ])
    .card();
