// Generated from the card store by `just card header`: notes go below the end marker.
//! Bottle Golems {4}
//! Artifact Creature — Golem, 3/3
//!
//! Trample
//! When this creature dies, you gain life equal to its power.
// End of the generated card header.
// Provisional (unread 532e7acc2d94, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BottleGolems
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::DIES).effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Power(Objects::This),
        }),
    ])
    .card();
