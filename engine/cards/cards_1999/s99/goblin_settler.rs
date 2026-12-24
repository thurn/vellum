// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Settler {3}{R}
//! Creature — Goblin, 1/1
//!
//! When this creature enters, destroy target land.
// End of the generated card header.
// Provisional (unread f11153b50e74, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinSettler
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&destroy(target()))])
    .card();
