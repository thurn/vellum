// Generated from the card store by `just card header`: notes go below the end marker.
//! Haphazard Bombardment {5}{R}
//! Enchantment
//!
//! When this enchantment enters, choose four nonenchantment permanents you don't control and put an
//! aim counter on each of them.
//! At the beginning of your end step, if two or more permanents you don't control have an aim
//! counter on them, destroy one of those permanents at random.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Permanents you don't control have an aim counter on them".
const AIMED_AT: Filter = Filter::All(&[
    Filter::Not(&Filter::Whose(&Players::You)),
    Filter::WithCounter(Some(CounterKind::Aim)),
]);

pub static CARD: CardDef = Printed::HaphazardBombardment
    .abilities(&[
        when_enters(&sequence(&[
            choose_cards_among(
                you(),
                permanents(Filter::All(&[
                    Filter::Not(&Filter::Types(Types::ENCHANTMENT)),
                    Filter::Not(&Filter::Whose(&Players::You)),
                ])),
                4,
            ),
            add_counters(those(), CounterKind::Aim, 1),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(AIMED_AT)),
                Comparison::AtLeast,
                Amount::Fixed(2),
            ))
            // An indestructible permanent is never the one picked (ruling of 2018-04-27).
            .effect(&sequence(&[
                choose_at_random(permanents(Filter::All(&[
                    AIMED_AT,
                    Filter::Not(&Filter::Keywords(Keywords::INDESTRUCTIBLE)),
                ]))),
                destroy(those()),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
