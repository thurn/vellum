// Generated from the card store by `just card header`: notes go below the end marker.
//! Putrefy {1}{B}{G}
//! Instant
//!
//! Destroy target artifact or creature. It can't be regenerated.
// End of the generated card header.
// Provisional (unread 0186630b8aa8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Putrefy
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
            ]),
        ))
        .effect(&destroy_without_regeneration(target()))])
    .card();
