// Generated from the card store by `just card header`: notes go below the end marker.
//! Phyrexian Pegasus {2}{W}
//! Creature — Phyrexian Pegasus, 2/2
//!
//! Flying
//! Whenever this creature attacks, another target attacking creature without flying gains flying
//! until end of turn.
// End of the generated card header.
// Phase draft 6aadd2310ab8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhyrexianPegasus
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Attacking,
                    Filter::Not(&Filter::Keywords(Keywords::FLYING)),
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
