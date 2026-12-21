// Generated from the card store by `just card header`: notes go below the end marker.
//! Aerial Guide {2}{U}
//! Creature — Drake, 2/2
//!
//! Flying
//! Whenever this creature attacks, another target attacking creature gains flying until end of
//! turn.
// End of the generated card header.
// Phase draft 8b2049875239: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AerialGuide
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
            )
            .other(),
        )
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        ))])
    .card();
