// Generated from the card store by `just card header`: notes go below the end marker.
//! Delusions of Mediocrity {3}{U}
//! Enchantment
//!
//! When this enchantment enters, you gain 10 life.
//! When this enchantment leaves the battlefield, you lose 10 life.
// End of the generated card header.
// Phase draft bf6d5fd3f773: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DelusionsOfMediocrity
    .abilities(&[
        when_enters(&gain_life(you(), 10)),
        Ability::triggered(&Trigger::LEAVES).effect(&lose_life(you(), 10)),
    ])
    .card();
