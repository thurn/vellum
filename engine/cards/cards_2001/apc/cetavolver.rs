// Generated from the card store by `just card header`: notes go below the end marker.
//! Cetavolver {1}{U}
//! Creature — Volver, 1/1
//!
//! Kicker {1}{R} and/or {G} (You may pay an additional {1}{R} and/or {G} as you cast this spell.)
//! If this creature was kicked with its {1}{R} kicker, it enters with two +1/+1 counters on it and
//! with first strike.
//! If this creature was kicked with its {G} kicker, it enters with a +1/+1 counter on it and with
//! trample.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Cetavolver
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters_and(
            CounterKind::PlusOne,
            &Amount::Fixed(2),
            Keywords::FIRST_STRIKE,
        ))
        .only_if(&Condition::Paid(CastingKind::Kicker)),
        Ability::replacing(&Replacement::enters_with_counters_and(
            CounterKind::PlusOne,
            &Amount::Fixed(1),
            Keywords::TRAMPLE,
        ))
        .only_if(&Condition::Paid(CastingKind::SecondKicker)),
    ])
    .casting(&[
        CastingOption::Kicker {
            cost: mana("{1}{R}"),
            min_x: 0,
            parts: &[],
        },
        CastingOption::Kicker {
            cost: mana("{G}"),
            min_x: 0,
            parts: &[],
        },
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
