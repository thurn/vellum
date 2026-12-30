// Generated from the card store by `just card header`: notes go below the end marker.
//! Putrid Warrior {W}{B}
//! Creature — Zombie Soldier Warrior, 2/2
//!
//! Whenever this creature deals damage, choose one —
//! • Each player loses 1 life.
//! • Each player gains 1 life.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PutridWarrior
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_DAMAGE).choosing(&Modal::choose_one(&[
            Mode::new(&lose_life(each_player(), 1), &[]),
            Mode::new(&gain_life(each_player(), 1), &[]),
        ])),
    ])
    .card();
