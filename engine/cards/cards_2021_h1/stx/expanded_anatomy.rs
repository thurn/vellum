// Generated from the card store by `just card header`: notes go below the end marker.
//! Expanded Anatomy {3}
//! Sorcery — Lesson
//!
//! Put two +1/+1 counters on target creature. It gains vigilance until end of turn.
// End of the generated card header.
// Phase draft f21aa48c404b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ExpandedAnatomy
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 2),
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::VIGILANCE)],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
