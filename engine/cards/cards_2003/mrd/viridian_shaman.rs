// Generated from the card store by `just card header`: notes go below the end marker.
//! Viridian Shaman {2}{G}
//! Creature — Elf Shaman, 2/2
//!
//! When this creature enters, destroy target artifact.
// End of the generated card header.
// Provisional (unread cab053ad023e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ViridianShaman
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&destroy(target()))])
    .card();
