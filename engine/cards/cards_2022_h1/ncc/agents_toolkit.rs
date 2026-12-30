// Generated from the card store by `just card header`: notes go below the end marker.
//! Agent's Toolkit {1}{G}{U}
//! Artifact — Clue
//!
//! This artifact enters with a +1/+1 counter, a flying counter, a deathtouch counter, and a shield
//! counter on it. (If it would be dealt damage or destroyed, remove a shield counter from it
//! instead.)
//! Whenever a creature you control enters, you may move a counter from this artifact onto that
//! creature.
//! {2}, Sacrifice this artifact: Draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AgentsToolkit
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(1),
        )),
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Flying,
            &Amount::Fixed(1),
        ))
        .in_paragraph_before(),
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Deathtouch,
            &Amount::Fixed(1),
        ))
        .in_paragraph_before(),
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Shield,
            &Amount::Fixed(1),
        ))
        .in_paragraph_before(),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Enters,
                    vellum_card::Subject::A(creature_you_control()),
                )
            },
        )
        .effect(&may(
            you(),
            &move_a_chosen_counter(this(), Objects::TriggeredOn),
        )),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::SACRIFICE])).effect(&draw(you(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
