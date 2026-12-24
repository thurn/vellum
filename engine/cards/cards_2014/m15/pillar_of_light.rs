// Generated from the card store by `just card header`: notes go below the end marker.
//! Pillar of Light {2}{W}
//! Instant
//!
//! Exile target creature with toughness 4 or greater.
// End of the generated card header.
// Provisional (unread 8f575385d49c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PillarOfLight
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), toughness_at_least(4)]),
        ))
        .effect(&exile(target()))])
    .card();
