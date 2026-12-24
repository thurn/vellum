// Generated from the card store by `just card header`: notes go below the end marker.
//! Spin Out {1}{B}{B}
//! Instant
//!
//! Destroy target creature or Vehicle.
// End of the generated card header.
// Provisional (unread 0a47dab9dd7c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpinOut
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Vehicle),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
