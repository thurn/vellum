// Generated from the card store by `just card header`: notes go below the end marker.
//! Inquisitor Exarch {W}{W}
//! Creature — Phyrexian Cleric, 2/2
//!
//! When this creature enters, choose one —
//! • You gain 2 life.
//! • Target opponent loses 2 life.
// End of the generated card header.
// Provisional (unread ae8033647dab, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InquisitorExarch
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).choosing(&Modal::choose_one(&[
            Mode::new(&gain_life(you(), 2), &[]),
            Mode::new(&lose_life(target_player(), 2), &[TargetSpec::opponent()]),
        ])),
    ])
    .card();
