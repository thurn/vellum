// Generated from the card store by `just card header`: notes go below the end marker.
//! Ravenous Giant {2}{R}{R}
//! Creature — Giant, 5/5
//!
//! At the beginning of your upkeep, this creature deals 1 damage to you.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RavenousGiant
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&deal_damage_to(you(), 1)),
    ])
    .card();
