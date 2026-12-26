// Generated from the card store by `just card header`: notes go below the end marker.
//! Pause for Reflection {2}{G}
//! Instant
//!
//! Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell
//! pays for {1} or one mana of that creature's color.)
//! Prevent all combat damage that would be dealt this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::PauseForReflection
    .keywords(Keywords::CONVOKE)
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
