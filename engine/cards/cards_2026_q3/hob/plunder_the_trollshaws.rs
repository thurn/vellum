// Generated from the card store by `just card header`: notes go below the end marker.
//! Plunder the Trollshaws {1}{U}
//! Instant
//!
//! Draw a card. If this spell was cast from a graveyard, draw two cards instead.
//! Flashback {3}{U} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (unread f46efa655439, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PlunderTheTrollshaws
    .abilities(&[Ability::spell().effect(&if_else(
        Condition::CastFrom(Objects::This, Zone::Graveyard),
        &draw(you(), 2),
        &draw(you(), 1),
    ))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{3}{U}"),
        parts: &[],
    }])
    .card();
