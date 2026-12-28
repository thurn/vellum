// Generated from the card store by `just card header`: notes go below the end marker.
//! Rushing-Tide Zubera {2}{U}{U}
//! Creature — Zubera Spirit, 3/3
//!
//! When this creature dies, if 4 or more damage was dealt to it this turn, draw three cards.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RushingTideZubera
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .only_if(&Condition::Compare(
            Amount::DamageTakenThisTurn(&Objects::This),
            Comparison::AtLeast,
            Amount::Fixed(4),
        ))
        .effect(&draw(you(), 3))])
    .card();
