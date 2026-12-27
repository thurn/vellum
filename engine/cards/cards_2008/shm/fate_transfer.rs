// Generated from the card store by `just card header`: notes go below the end marker.
//! Fate Transfer {1}{U/B}
//! Instant
//!
//! Move all counters from target creature onto another target creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FateTransfer
    .abilities(&[Ability::spell()
        .targeting(&[TargetSpec::creature(), TargetSpec::creature().distinct()])
        .effect(&Effect::Keyword(&KeywordEffect::MoveAllCounters {
            from: target(),
            to: nth_target(1),
        }))])
    .card();
