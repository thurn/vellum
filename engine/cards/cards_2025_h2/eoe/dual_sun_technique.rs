// Generated from the card store by `just card header`: notes go below the end marker.
//! Dual-Sun Technique {1}{W}
//! Instant
//!
//! Target creature you control gains double strike until end of turn. If it has a +1/+1 counter on
//! it, draw a card.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DualSunTechnique
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(creature_you_control()))
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
                Duration::EndOfTurn,
            ),
            if_then(
                Condition::Is(target(), with_counter(CounterKind::PlusOne)),
                &draw(you(), 1),
            ),
        ]))])
    .card();
