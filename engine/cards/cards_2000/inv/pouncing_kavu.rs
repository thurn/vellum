// Generated from the card store by `just card header`: notes go below the end marker.
//! Pouncing Kavu {1}{R}
//! Creature — Kavu, 1/1
//!
//! Kicker {2}{R} (You may pay an additional {2}{R} as you cast this spell.)
//! First strike
//! If this creature was kicked, it enters with two +1/+1 counters on it and with haste.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PouncingKavu
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::replacing(&Replacement::enters_with_counters_and(
        CounterKind::PlusOne,
        &Amount::Fixed(2),
        Keywords::HASTE,
    ))
    .only_if(&Condition::Paid(CastingKind::Kicker))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{2}{R}"),
        min_x: 0,
        parts: &[],
    }])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
