// Generated from the card store by `just card header`: notes go below the end marker.
//! Rabid Rats {1}{B}
//! Creature — Rat, 1/1
//!
//! {T}: Target blocking creature gets -1/-1 until end of turn.
// End of the generated card header.
// Provisional (unread 497d79346094, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RabidRats
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Blocking]),
        ))
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-1, -1)],
            Duration::EndOfTurn,
        ))])
    .card();
