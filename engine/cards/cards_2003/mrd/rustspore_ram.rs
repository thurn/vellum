// Generated from the card store by `just card header`: notes go below the end marker.
//! Rustspore Ram {4}
//! Artifact Creature — Sheep, 1/3
//!
//! When this creature enters, destroy target Equipment.
// End of the generated card header.
// Provisional (unread ac817fedef8b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RustsporeRam
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Subtype(Subtype::Equipment),
        ))
        .effect(&destroy(target()))])
    .card();
