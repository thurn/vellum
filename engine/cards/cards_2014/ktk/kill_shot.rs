// Generated from the card store by `just card header`: notes go below the end marker.
//! Kill Shot {2}{W}
//! Instant
//!
//! Destroy target attacking creature.
// End of the generated card header.
// Provisional (unread b822481ad492, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KillShot
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
        ))
        .effect(&destroy(target()))])
    .card();
