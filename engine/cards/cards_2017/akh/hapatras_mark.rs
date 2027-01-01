// Generated from the card store by `just card header`: notes go below the end marker.
//! Hapatra's Mark {G}
//! Instant
//!
//! Target creature you control gains hexproof until end of turn. Remove all -1/-1 counters from it.
//! (A creature with hexproof can't be the target of spells or abilities your opponents control.)
// End of the generated card header.
// Provisional (unread c6f7758060f8, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HapatrasMark
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::HEXPROOF)],
                Duration::EndOfTurn,
            ),
            Effect::Counters(CounterEffect::RemoveCounters {
                objects: target(),
                kind: Some(CounterKind::MinusOne),
                count: Amount::Counters(target(), CounterKind::MinusOne),
                up_to: false,
            }),
        ]))])
    .card();
