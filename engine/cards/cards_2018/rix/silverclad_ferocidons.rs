// Generated from the card store by `just card header`: notes go below the end marker.
//! Silverclad Ferocidons {5}{R}{R}
//! Creature — Dinosaur, 8/5
//!
//! Enrage — Whenever this creature is dealt damage, each opponent sacrifices a permanent of their
//! choice.
// End of the generated card header.
// Provisional (unread 9275c4d2ee93, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SilvercladFerocidons
    .abilities(&[Ability::triggered(&Trigger::IS_DEALT_DAMAGE)
        .enrage()
        .effect(&sacrifice_chosen(each_opponent(), Filter::Any, 1))])
    .card();
