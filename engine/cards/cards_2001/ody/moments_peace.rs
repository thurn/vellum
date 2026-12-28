// Generated from the card store by `just card header`: notes go below the end marker.
//! Moment's Peace {1}{G}
//! Instant
//!
//! Prevent all combat damage that would be dealt this turn.
//! Flashback {2}{G} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MomentsPeace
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
    .casting(&[CastingOption::Flashback {
        cost: mana("{2}{G}"),
        parts: &[],
    }])
    .card();
