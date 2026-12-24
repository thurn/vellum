// Generated from the card store by `just card header`: notes go below the end marker.
//! Ravaging Horde {3}{R}{R}
//! Creature — Human Soldier, 3/3
//!
//! When this creature enters, destroy target land.
// End of the generated card header.
// Provisional (unread 9343fe01993d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RavagingHorde
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&destroy(target()))])
    .card();
