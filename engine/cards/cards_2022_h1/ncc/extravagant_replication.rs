// Generated from the card store by `just card header`: notes go below the end marker.
//! Extravagant Replication {4}{U}{U}
//! Enchantment
//!
//! At the beginning of your upkeep, create a token that's a copy of another target nonland
//! permanent you control.
// End of the generated card header.
// Phase draft 54edae9070f7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ExtravagantReplication
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Not(&Filter::Types(Types::LAND)),
                        Filter::Whose(&Players::You),
                    ]),
                )
                .other(),
            )
            .effect(&create_copy(you(), target())),
    ])
    .card();
