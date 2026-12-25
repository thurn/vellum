// Generated from the card store by `just card header`: notes go below the end marker.
//! Medicine Runner {1}{G/W}
//! Creature — Elf Cleric, 2/1
//!
//! When this creature enters, you may remove a counter from target permanent.
// End of the generated card header.
// Provisional (unread ea841e5885aa, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MedicineRunner
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
        .effect(&may(you(), &remove_any_counters(target(), 1)))])
    .card();
