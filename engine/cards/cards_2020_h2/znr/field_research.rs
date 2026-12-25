// Generated from the card store by `just card header`: notes go below the end marker.
//! Field Research {2}{U}
//! Sorcery
//!
//! Kicker {2}{U} (You may pay an additional {2}{U} as you cast this spell.)
//! Draw two cards. If this spell was kicked, draw three cards instead.
// End of the generated card header.
// Provisional (unread 915d478106b9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FieldResearch
    .abilities(&[Ability::spell().effect(&if_else(
        Condition::Paid(CastingKind::Kicker),
        &draw(you(), 3),
        &draw(you(), 2),
    ))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{2}{U}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
