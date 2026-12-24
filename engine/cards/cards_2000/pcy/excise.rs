// Generated from the card store by `just card header`: notes go below the end marker.
//! Excise {X}{W}
//! Instant
//!
//! Exile target attacking creature unless its controller pays {X}.
// End of the generated card header.
// Provisional (unread 038eea3625fe, rulings, ui): `just set debt` says what is left to settle.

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
