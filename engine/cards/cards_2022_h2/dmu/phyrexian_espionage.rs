// Generated from the card store by `just card header`: notes go below the end marker.
//! Phyrexian Espionage {2}{U}
//! Sorcery
//!
//! Kicker {1}{B} (You may pay an additional {1}{B} as you cast this spell.)
//! Draw two cards. If this spell was kicked, each opponent discards a card.
// End of the generated card header.
// Provisional (unread 7980648b3933, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhyrexianEspionage
    .abilities(&[Ability::spell().effect(&sequence(&[
        draw(you(), 2),
        if_then(
            Condition::Paid(CastingKind::Kicker),
            &discard(each_opponent(), 1),
        ),
    ]))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{1}{B}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
