// Generated from the card store by `just card header`: notes go below the end marker.
//! Infantry Veteran {W}
//! Creature — Human Soldier, 1/1
//!
//! {T}: Target attacking creature gets +1/+1 until end of turn.
// End of the generated card header.
// Phase draft 7c6d04a2b25d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InfantryVeteran
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
        ))
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ))])
    .card();
