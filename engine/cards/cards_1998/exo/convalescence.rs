// Generated from the card store by `just card header`: notes go below the end marker.
//! Convalescence {1}{W}
//! Enchantment
//!
//! At the beginning of your upkeep, if you have 10 or less life, you gain 1 life.
// End of the generated card header.
// Provisional (unread 908f9bbb1eb2, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Convalescence
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&Condition::Compare(
                Amount::Life(Players::You),
                Comparison::AtMost,
                Amount::Fixed(10),
            ))
            .effect(&gain_life(you(), 1)),
    ])
    .card();
