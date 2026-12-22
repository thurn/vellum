// Generated from the card store by `just card header`: notes go below the end marker.
//! Trained Condor {2}{U}
//! Creature — Bird, 2/1
//!
//! Flying
//! Whenever this creature attacks, another target creature you control gains flying until end of
//! turn.
// End of the generated card header.
// Phase draft ab2e85396bb9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TrainedCondor
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            )
            .other(),
        )
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        ))])
    .card();
