// Generated from the card store by `just card header`: notes go below the end marker.
//! Majestic Heliopterus {3}{W}
//! Creature — Dinosaur, 2/2
//!
//! Flying
//! Whenever this creature attacks, another target Dinosaur you control gains flying until end of
//! turn.
// End of the generated card header.
// Phase draft ff98cd3643d6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MajesticHeliopterus
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Subtype(Subtype::Dinosaur),
                    Filter::Whose(&Players::You),
                ]),
            )
            .other(),
        )
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        ))])
    .card();
