// Generated from the card store by `just card header`: notes go below the end marker.
//! Run Amok {1}{R}
//! Instant
//!
//! Target attacking creature gets +3/+3 and gains trample until end of turn.
// End of the generated card header.
// Phase draft 0260099ef75b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RunAmok
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
        ))
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(3, 3),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
