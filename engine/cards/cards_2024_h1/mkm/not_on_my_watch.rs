// Generated from the card store by `just card header`: notes go below the end marker.
//! Not on My Watch {1}{W}
//! Instant
//!
//! Exile target attacking creature.
// End of the generated card header.
// Provisional (unread 23fb9fa39ab8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NotOnMyWatch
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
        ))
        .effect(&exile(target()))])
    .card();
