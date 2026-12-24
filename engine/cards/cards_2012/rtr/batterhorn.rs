// Generated from the card store by `just card header`: notes go below the end marker.
//! Batterhorn {4}{R}
//! Creature — Beast, 4/3
//!
//! When this creature enters, you may destroy target artifact.
// End of the generated card header.
// Provisional (unread e4cac28098db, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Batterhorn
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&may(you(), &destroy(target())))])
    .card();
