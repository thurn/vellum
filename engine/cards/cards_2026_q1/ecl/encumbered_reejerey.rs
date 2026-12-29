// Generated from the card store by `just card header`: notes go below the end marker.
//! Encumbered Reejerey {1}{W}
//! Creature — Merfolk Soldier, 5/4
//!
//! This creature enters with three -1/-1 counters on it.
//! Whenever this creature becomes tapped while it has a -1/-1 counter on it, remove a -1/-1 counter
//! from it.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EncumberedReejerey
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::MinusOne,
            &Amount::Fixed(3),
        )),
        Ability::triggered(&Trigger::BECOMES_TAPPED)
            .triggers_while(&Condition::Compare(
                Amount::Counters(Objects::This, CounterKind::MinusOne),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&remove_counters(this(), CounterKind::MinusOne, 1)),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
