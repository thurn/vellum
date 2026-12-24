// Generated from the card store by `just card header`: notes go below the end marker.
//! Collar the Culprit {3}{W}
//! Instant
//!
//! Destroy target creature with toughness 4 or greater.
// End of the generated card header.
// Provisional (unread 59bdfd9f61b3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CollarTheCulprit
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), toughness_at_least(4)]),
        ))
        .effect(&destroy(target()))])
    .card();
