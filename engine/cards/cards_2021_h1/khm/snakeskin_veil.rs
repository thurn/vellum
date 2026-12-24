// Generated from the card store by `just card header`: notes go below the end marker.
//! Snakeskin Veil {G}
//! Instant
//!
//! Put a +1/+1 counter on target creature you control. It gains hexproof until end of turn. (It
//! can't be the target of spells or abilities your opponents control.)
// End of the generated card header.
// Provisional (unread bb1f431ebfba, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SnakeskinVeil
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 1),
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::HEXPROOF)],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
