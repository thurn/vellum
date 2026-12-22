// Generated from the card store by `just card header`: notes go below the end marker.
//! Garrison Griffin {2}{W}
//! Creature — Griffin, 2/2
//!
//! Flying
//! Whenever this creature attacks, target Knight you control gains flying until end of turn.
// End of the generated card header.
// Phase draft 798504d66db1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GarrisonGriffin
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Subtype(Subtype::Knight),
                Filter::Whose(&Players::You),
            ]),
        ))
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        ))])
    .card();
