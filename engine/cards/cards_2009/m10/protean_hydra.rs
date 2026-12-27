// Generated from the card store by `just card header`: notes go below the end marker.
//! Protean Hydra {X}{G}
//! Creature — Hydra, 0/0
//!
//! This creature enters with X +1/+1 counters on it.
//! If damage would be dealt to this creature, prevent that damage and remove that many +1/+1
//! counters from it.
//! Whenever a +1/+1 counter is removed from this creature, put two +1/+1 counters on it at the
//! beginning of the next end step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::ProteanHydra
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::X,
        )),
        Ability::replacing(&Replacement::prevents_damage_removing_up_to_that_many(
            CounterKind::PlusOne,
        )),
        Ability::triggered(&Trigger::each_counter_removed(
            CounterKind::PlusOne,
            Subject::This,
        ))
        .effect(&delay_with(3, this())),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&add_counters(Objects::Carried, CounterKind::PlusOne, 2)),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
