// Generated from the card store by `just card header`: notes go below the end marker.
//! Dynamite Diver {R}
//! Creature — Goblin Pilot, 1/1
//!
//! This creature saddles Mounts and crews Vehicles as though its power were 2 greater.
//! When this creature dies, it deals 1 damage to any target.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::DynamiteDiver
    .abilities(&[
        Ability::rule_change(&crews_with(Objects::This, CrewPower::Plus(2))),
        Ability::triggered(&Trigger::DIES)
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(1)),
    ])
    .card();
