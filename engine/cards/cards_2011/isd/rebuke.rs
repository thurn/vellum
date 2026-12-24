// Generated from the card store by `just card header`: notes go below the end marker.
//! Rebuke {2}{W}
//! Instant
//!
//! Destroy target attacking creature.
// End of the generated card header.
// Provisional (unread 90cb0ca15cab, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Rebuke
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
        ))
        .effect(&destroy(target()))])
    .card();
