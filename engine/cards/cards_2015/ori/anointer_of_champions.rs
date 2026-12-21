// Generated from the card store by `just card header`: notes go below the end marker.
//! Anointer of Champions {W}
//! Creature — Human Cleric, 1/1
//!
//! {T}: Target attacking creature gets +1/+1 until end of turn.
// End of the generated card header.
// Phase draft 21d89eee7a84: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AnointerOfChampions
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
