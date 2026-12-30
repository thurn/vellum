// Generated from the card store by `just card header`: notes go below the end marker.
//! Faerie Squadron {U}
//! Creature — Faerie, 1/1
//!
//! Kicker {3}{U} (You may pay an additional {3}{U} as you cast this spell.)
//! If this creature was kicked, it enters with two +1/+1 counters on it and with flying.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FaerieSquadron
    .abilities(&[Ability::replacing(&Replacement::enters_with_counters_and(
        CounterKind::PlusOne,
        &Amount::Fixed(2),
        Keywords::FLYING,
    ))
    .only_if(&Condition::Paid(CastingKind::Kicker))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{3}{U}"),
        min_x: 0,
        parts: &[],
    }])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
