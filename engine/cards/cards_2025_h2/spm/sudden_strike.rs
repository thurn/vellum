// Generated from the card store by `just card header`: notes go below the end marker.
//! Sudden Strike {1}{W}
//! Instant
//!
//! Destroy target attacking or blocking creature.
// End of the generated card header.
// Provisional (unread b20a28cfc4a7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SuddenStrike
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::AnyOf(&[Filter::Attacking, Filter::Blocking]),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
