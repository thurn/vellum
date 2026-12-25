// Generated from the card store by `just card header`: notes go below the end marker.
//! Sphinx of Lost Truths {3}{U}{U}
//! Creature — Sphinx, 3/5
//!
//! Kicker {1}{U} (You may pay an additional {1}{U} as you cast this spell.)
//! Flying
//! When this creature enters, draw three cards. Then if it wasn't kicked, discard three cards.
// End of the generated card header.
// Provisional (unread 05624706faf1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SphinxOfLostTruths
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&sequence(&[
        draw(you(), 3),
        if_then(
            Condition::Not(&Condition::Paid(CastingKind::Kicker)),
            &discard(you(), 3),
        ),
    ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::StopThen])
        .refers(&[(1, Reference::It)])])
    .casting(&[CastingOption::Kicker {
        cost: mana("{1}{U}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
