// Generated from the card store by `just card header`: notes go below the end marker.
//! Delusions of Mediocrity {3}{U}
//! Enchantment
//!
//! When this enchantment enters, you gain 10 life.
//! When this enchantment leaves the battlefield, you lose 10 life.
// End of the generated card header.
// Provisional (unread bf6d5fd3f773, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DelusionsOfMediocrity
    .abilities(&[
        when_enters(&gain_life(you(), 10)),
        Ability::triggered(&Trigger::LEAVES).effect(&lose_life(you(), 10)),
    ])
    .card();
