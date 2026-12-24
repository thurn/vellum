// Generated from the card store by `just card header`: notes go below the end marker.
//! Go for the Throat {1}{B}
//! Instant
//!
//! Destroy target nonartifact creature.
// End of the generated card header.
// Provisional (unread b69d82d0b0a6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoForTheThroat
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Types(Types::ARTIFACT)),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
