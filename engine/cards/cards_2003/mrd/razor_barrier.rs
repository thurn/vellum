// Generated from the card store by `just card header`: notes go below the end marker.
//! Razor Barrier {1}{W}
//! Instant
//!
//! Target permanent you control gains protection from artifacts or from the color of your choice
//! until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RazorBarrier
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::Whose(&Players::You)))
        .effect(&modify(
            target(),
            &[Modification::AddProtection(
                Protection::ArtifactOrChosenColor,
            )],
            Duration::EndOfTurn,
        ))])
    .card();
