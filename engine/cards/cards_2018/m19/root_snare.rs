// Generated from the card store by `just card header`: notes go below the end marker.
//! Root Snare {1}{G}
//! Instant
//!
//! Prevent all combat damage that would be dealt this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RootSnare
    .abilities(&[Ability::spell().effect(&prevent_damage(
        Recipients::Both(
            Players::EachPlayer,
            Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::Any,
            },
        ),
        Prevention::All,
        None,
        PreventSide::To,
        true,
    ))])
    .card();
