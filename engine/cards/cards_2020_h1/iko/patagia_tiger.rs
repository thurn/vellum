// Generated from the card store by `just card header`: notes go below the end marker.
//! Patagia Tiger {4}{W}
//! Creature — Cat, 3/4
//!
//! Flying
//! When this creature enters, target Human you control gets +2/+2 until end of turn.
// End of the generated card header.
// Phase draft b6b1d7195655: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PatagiaTiger
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Subtype(Subtype::Human),
                Filter::Whose(&Players::You),
            ]),
        ))
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        ))])
    .card();
