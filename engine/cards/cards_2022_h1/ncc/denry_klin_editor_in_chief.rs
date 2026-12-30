// Generated from the card store by `just card header`: notes go below the end marker.
//! Denry Klin, Editor in Chief {2}{W}{U}
//! Legendary Creature — Cat Advisor, 2/2
//!
//! Denry Klin enters with your choice of a +1/+1, first strike, or vigilance counter on it.
//! Whenever a nontoken creature you control enters, if Denry Klin has counters on it, put the same
//! number of each kind of counter on that creature.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DenryKlinEditorInChief
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_choice_of_counters(&[
            CounterKind::PlusOne,
            CounterKind::FirstStrike,
            CounterKind::Vigilance,
        ])),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Enters,
                    vellum_card::Subject::A(Filter::All(&[creature_you_control(), nontoken()])),
                )
            },
        )
        .only_if(&Condition::Is(this(), with_any_counter()))
        .effect(&put_counters_of(this(), Objects::TriggeredOn)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
