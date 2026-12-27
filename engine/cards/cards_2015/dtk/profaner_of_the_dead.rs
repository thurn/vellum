// Generated from the card store by `just card header`: notes go below the end marker.
//! Profaner of the Dead {3}{U}
//! Creature — Snake Wizard, 3/3
//!
//! Exploit (When this creature enters, you may sacrifice a creature.)
//! When this creature exploits a creature, return to their owners' hands all creatures your
//! opponents control with toughness less than the exploited creature's toughness.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ProfanerOfTheDead
    .abilities(&[
        Ability::exploit(),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Exploits,
                    vellum_card::Subject::This,
                )
            },
        )
        .effect(&return_to_hand(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::EachOpponent),
            // The exploited creature has left the battlefield: its toughness as it last was
            // there.
            Filter::stat(
                Stat::Toughness,
                Comparison::LessThan,
                StatValue::Amount(&Amount::Toughness(Objects::TriggeredOn)),
            ),
        ])))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
