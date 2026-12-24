// Generated from the card store by `just card header`: notes go below the end marker.
//! Expel {2}{W}
//! Instant
//!
//! Exile target tapped creature.
// End of the generated card header.
// Provisional (unread 33f41908aee5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Expel
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Tapped]),
        ))
        .effect(&exile(target()))])
    .card();
