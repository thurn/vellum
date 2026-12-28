// Generated from the card store by `just card header`: notes go below the end marker.
//! Burning-Eye Zubera {2}{R}{R}
//! Creature — Zubera Spirit, 3/3
//!
//! When this creature dies, if 4 or more damage was dealt to it this turn, this creature deals 3
//! damage to any target.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BurningEyeZubera
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::any_target())
        .only_if(&Condition::Compare(
            Amount::DamageTakenThisTurn(&Objects::This),
            Comparison::AtLeast,
            Amount::Fixed(4),
        ))
        .effect(&deal_damage_to_any_target(3))])
    .card();
