// Generated from the card store by `just card header`: notes go below the end marker.
//! Exemplar of Light {2}{W}{W}
//! Creature — Angel, 3/3
//!
//! Flying
//! Whenever you gain life, put a +1/+1 counter on this creature.
//! Whenever you put one or more +1/+1 counters on this creature, draw a card. This ability triggers
//! only once each turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ExemplarOfLight
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::YOU_GAIN_LIFE).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
        Ability::triggered(
            &const {
                Trigger::counters_put(Some(CounterKind::PlusOne), vellum_card::Subject::This)
                    .batched()
                    .whose(Players::You)
            },
        )
        .triggers_once_each_turn()
        .effect(&draw(you(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
