// Generated from the card store by `just card header`: notes go below the end marker.
//! Roc Charger {2}{W}
//! Creature — Bird, 1/3
//!
//! Flying
//! Whenever this creature attacks, target attacking creature without flying gains flying until end
//! of turn.
// End of the generated card header.
// Phase draft 9ee9c15bd6ea: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RocCharger
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Attacking,
                Filter::Not(&Filter::Keywords(Keywords::FLYING)),
            ]),
        ))
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        ))])
    .card();
