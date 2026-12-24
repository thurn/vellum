// Generated from the card store by `just card header`: notes go below the end marker.
//! Death Stroke {B}{B}
//! Sorcery
//!
//! Destroy target tapped creature.
// End of the generated card header.
// Provisional (unread 2ed0f0b76225, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeathStroke
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Tapped]),
        ))
        .effect(&destroy(target()))])
    .card();
