// Generated from the card store by `just card header`: notes go below the end marker.
//! Sungold Barrage {2}{W}
//! Instant
//!
//! Destroy target creature with toughness 4 or greater.
// End of the generated card header.
// Provisional (unread bb9272c122d9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SungoldBarrage
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), toughness_at_least(4)]),
        ))
        .effect(&destroy(target()))])
    .card();
