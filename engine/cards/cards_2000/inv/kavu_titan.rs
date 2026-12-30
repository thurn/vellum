// Generated from the card store by `just card header`: notes go below the end marker.
//! Kavu Titan {1}{G}
//! Creature — Kavu, 2/2
//!
//! Kicker {2}{G} (You may pay an additional {2}{G} as you cast this spell.)
//! If this creature was kicked, it enters with three +1/+1 counters on it and with trample.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KavuTitan
    .abilities(&[Ability::replacing(&Replacement::enters_with_counters_and(
        CounterKind::PlusOne,
        &Amount::Fixed(3),
        Keywords::TRAMPLE,
    ))
    .only_if(&Condition::Paid(CastingKind::Kicker))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{2}{G}"),
        min_x: 0,
        parts: &[],
    }])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
