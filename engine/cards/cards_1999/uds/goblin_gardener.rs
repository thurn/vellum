// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Gardener {3}{R}
//! Creature — Goblin, 2/1
//!
//! When this creature dies, destroy target land.
// End of the generated card header.
// Provisional (unread 8226b82e4319, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinGardener
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&destroy(target()))])
    .card();
