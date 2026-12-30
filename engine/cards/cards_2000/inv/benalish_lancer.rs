// Generated from the card store by `just card header`: notes go below the end marker.
//! Benalish Lancer {2}{W}
//! Creature — Human Knight, 2/2
//!
//! Kicker {2}{W} (You may pay an additional {2}{W} as you cast this spell.)
//! If this creature was kicked, it enters with two +1/+1 counters on it and with first strike.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BenalishLancer
    .abilities(&[Ability::replacing(&Replacement::enters_with_counters_and(
        CounterKind::PlusOne,
        &Amount::Fixed(2),
        Keywords::FIRST_STRIKE,
    ))
    .only_if(&Condition::Paid(CastingKind::Kicker))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{2}{W}"),
        min_x: 0,
        parts: &[],
    }])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
