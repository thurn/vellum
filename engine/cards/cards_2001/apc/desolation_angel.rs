// Generated from the card store by `just card header`: notes go below the end marker.
//! Desolation Angel {3}{B}{B}
//! Creature — Angel, 5/4
//!
//! Kicker {W}{W} (You may pay an additional {W}{W} as you cast this spell.)
//! Flying
//! When this creature enters, destroy all lands you control. If it was kicked, destroy all lands
//! instead.
// End of the generated card header.
// Provisional (unread d30b240f7525, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DesolationAngel
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&if_else(
        Condition::Paid(CastingKind::Kicker),
        &destroy(permanents(Filter::Types(Types::LAND))),
        &destroy(permanents(Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Whose(&Players::You),
        ]))),
    ))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{W}{W}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
