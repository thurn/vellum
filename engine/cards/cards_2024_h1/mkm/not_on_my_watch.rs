// Generated from the card store by `just card header`: notes go below the end marker.
//! Not on My Watch {1}{W}
//! Instant
//!
//! Exile target attacking creature.
// End of the generated card header.
// Phase draft 23fb9fa39ab8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NotOnMyWatch
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
        ))
        .effect(&exile(target()))])
    .card();
