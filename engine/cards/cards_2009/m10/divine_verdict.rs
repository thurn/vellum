// Generated from the card store by `just card header`: notes go below the end marker.
//! Divine Verdict {3}{W}
//! Instant
//!
//! Destroy target attacking or blocking creature.
// End of the generated card header.
// Provisional (unread 1b6ae42700ba, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DivineVerdict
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
