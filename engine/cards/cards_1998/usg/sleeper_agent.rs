// Generated from the card store by `just card header`: notes go below the end marker.
//! Sleeper Agent {B}
//! Creature — Phyrexian Minion, 3/3
//!
//! When this creature enters, target opponent gains control of it.
//! At the beginning of your upkeep, this creature deals 2 damage to you.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SleeperAgent
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::opponent())
            .effect(&modify(
                this(),
                &[Modification::ControlBy(&target_player())],
                Duration::Indefinite,
            )),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&deal_damage_to(you(), 2)),
    ])
    .card();
