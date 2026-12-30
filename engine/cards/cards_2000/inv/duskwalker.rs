// Generated from the card store by `just card header`: notes go below the end marker.
//! Duskwalker {B}
//! Creature — Human Minion, 1/1
//!
//! Kicker {3}{B} (You may pay an additional {3}{B} as you cast this spell.)
//! If this creature was kicked, it enters with two +1/+1 counters on it and with fear. (It can't be
//! blocked except by artifact creatures and/or black creatures.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Duskwalker
    .abilities(&[Ability::replacing(&Replacement::enters_with_counters_and(
        CounterKind::PlusOne,
        &Amount::Fixed(2),
        Keywords::FEAR,
    ))
    .only_if(&Condition::Paid(CastingKind::Kicker))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{3}{B}"),
        min_x: 0,
        parts: &[],
    }])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
