// Generated from the card store by `just card header`: notes go below the end marker.
//! Fire Snake {4}{R}
//! Creature — Snake, 3/1
//!
//! When this creature dies, destroy target land.
// End of the generated card header.
// Provisional (unread 919183400636, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FireSnake
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&destroy(target()))])
    .card();
