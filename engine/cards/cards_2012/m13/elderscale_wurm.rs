// Generated from the card store by `just card header`: notes go below the end marker.
//! Elderscale Wurm {4}{G}{G}{G}
//! Creature — Wurm, 7/7
//!
//! Trample
//! When this creature enters, if your life total is less than 7, your life total becomes 7.
//! As long as you have 7 or more life, damage that would reduce your life total to less than 7
//! reduces it to 7 instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElderscaleWurm
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::Compare(
                Amount::Life(Players::You),
                Comparison::LessThan,
                Amount::Fixed(7),
            ))
            .effect(&set_life(you(), Amount::Fixed(7))),
        Ability::replacing(&Replacement::damage_life_floor(7)).only_if(&Condition::Compare(
            Amount::Life(Players::You),
            Comparison::AtLeast,
            Amount::Fixed(7),
        )),
    ])
    .card();
