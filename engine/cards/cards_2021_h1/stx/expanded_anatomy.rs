// Generated from the card store by `just card header`: notes go below the end marker.
//! Expanded Anatomy {3}
//! Sorcery — Lesson
//!
//! Put two +1/+1 counters on target creature. It gains vigilance until end of turn.
// End of the generated card header.
// Provisional (unread f21aa48c404b, rulings, ui): `just set debt` says what is left to settle.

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
