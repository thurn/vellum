// Generated from the card store by `just card header`: notes go below the end marker.
//! Bring to Trial {2}{W}
//! Sorcery
//!
//! Exile target creature with power 4 or greater.
// End of the generated card header.
// Provisional (unread 8a3151017c91, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BringToTrial
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), power_at_least(4)]),
        ))
        .effect(&exile(target()))])
    .card();
