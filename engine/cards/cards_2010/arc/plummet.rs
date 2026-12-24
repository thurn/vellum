// Generated from the card store by `just card header`: notes go below the end marker.
//! Plummet {1}{G}
//! Instant
//!
//! Destroy target creature with flying.
// End of the generated card header.
// Provisional (unread 6d7cedde0e62, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Plummet
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Keywords(Keywords::FLYING),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
