// Generated from the card store by `just card header`: notes go below the end marker.
//! Purge {1}{W}
//! Instant
//!
//! Destroy target artifact creature or black creature. It can't be regenerated.
// End of the generated card header.
// Provisional (unread 3ca2d3545e4e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Purge
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::CREATURE),
                ]),
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Colors(Colors::BLACK),
                ]),
            ]),
        ))
        .effect(&destroy_without_regeneration(target()))])
    .card();
