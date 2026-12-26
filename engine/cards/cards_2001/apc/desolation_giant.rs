// Generated from the card store by `just card header`: notes go below the end marker.
//! Desolation Giant {2}{R}{R}
//! Creature — Giant, 3/3
//!
//! Kicker {W}{W} (You may pay an additional {W}{W} as you cast this spell.)
//! When this creature enters, destroy all other creatures you control. If it was kicked, destroy
//! all other creatures instead.
// End of the generated card header.
// Provisional (unread 6d4defe9d298, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DesolationGiant
    .abilities(&[when_enters(&if_else(
        Condition::Paid(CastingKind::Kicker),
        &destroy(Objects::Other(&permanents(Filter::Types(Types::CREATURE)))),
        &destroy(Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])))),
    ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .casting(&[CastingOption::Kicker {
        cost: mana("{W}{W}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
