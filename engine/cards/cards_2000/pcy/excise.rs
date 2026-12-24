// Generated from the card store by `just card header`: notes go below the end marker.
//! Excise {X}{W}
//! Instant
//!
//! Exile target attacking creature unless its controller pays {X}.
// End of the generated card header.
// Phase draft 038eea3625fe: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Excise
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
        ))
        .effect(&unless_pays(
            &exile(target()),
            its_controller(),
            mana("{X}"),
        ))])
    .card();
