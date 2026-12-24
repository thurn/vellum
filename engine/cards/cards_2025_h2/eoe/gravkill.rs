// Generated from the card store by `just card header`: notes go below the end marker.
//! Gravkill {3}{B}
//! Instant
//!
//! Exile target creature or Spacecraft.
// End of the generated card header.
// Provisional (unread 27eedcdc31bf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Gravkill
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Spacecraft),
            ]),
        ))
        .effect(&exile(target()))])
    .card();
