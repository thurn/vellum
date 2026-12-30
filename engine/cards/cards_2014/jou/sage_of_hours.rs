// Generated from the card store by `just card header`: notes go below the end marker.
//! Sage of Hours {1}{U}
//! Creature — Human Wizard, 1/1
//!
//! Heroic — Whenever you cast a spell that targets this creature, put a +1/+1 counter on it.
//! Remove all +1/+1 counters from this creature: For each five counters removed this way, take an
//! extra turn after this one.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SageOfHours
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, targets_this()))
            .heroic()
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::activated(Cost::part(&CostPart::remove_all(CounterKind::PlusOne))).effect(
            &do_times(
                &Amount::DividedBy {
                    of: &Amount::Paid(PaidAmount::CountersPaid),
                    by: 5,
                },
                &extra_turn(you()),
            ),
        ),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
