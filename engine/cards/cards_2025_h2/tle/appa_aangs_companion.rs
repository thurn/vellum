// Generated from the card store by `just card header`: notes go below the end marker.
//! Appa, Aang's Companion {3}{W}
//! Legendary Creature — Bison Ally, 2/4
//!
//! Flying (This creature can't be blocked except by creatures with flying or reach.)
//! Whenever Appa attacks, another target attacking creature without flying gains flying until end
//! of turn.
// End of the generated card header.
// Phase draft 93f1c23e1f5c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AppaAangsCompanion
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
