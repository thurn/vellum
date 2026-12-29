// Generated from the card store by `just card header`: notes go below the end marker.
//! Adaptive Training Post {2}{U}
//! Artifact
//!
//! Whenever you cast an instant or sorcery spell, if this artifact has fewer than three charge
//! counters on it, put a charge counter on it.
//! Remove three charge counters from this artifact: When you next cast an instant or sorcery spell
//! this turn, copy it and you may choose new targets for the copy.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AdaptiveTrainingPost
    .abilities(&[
        Ability::triggered(&Trigger::casts(you(), instant_or_sorcery()))
            .only_if(&Condition::Compare(
                Amount::Counters(this(), CounterKind::Charge),
                Comparison::LessThan,
                Amount::Fixed(3),
            ))
            .effect(&add_counters(this(), CounterKind::Charge, 1)),
        Ability::activated(Cost::of_parts(&[CostPart::remove_n(
            CounterKind::Charge,
            3,
        )]))
        .effect(&delay(2)),
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery()).next_this_turn())
            .effect(&copy_spell(Objects::TriggeredOn)),
    ])
    .wordings(&[Wording::of(1)
        .joined(&[Join::And])
        .refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
