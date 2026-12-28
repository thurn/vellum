// Generated from the card store by `just card header`: notes go below the end marker.
//! Belladonna Took {1}{W}
//! Legendary Creature — Halfling Citizen, 2/2
//!
//! Whenever a token you control enters, you gain 1 life if this is the first time this ability has
//! resolved this turn. If it's the second time, draw a card. If it's the third time, put a +1/+1
//! counter on each creature you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[Filter::Whose(&Players::You), Filter::Token])),
);

pub static CARD: CardDef = Printed::BelladonnaTook
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&sequence(&[
        if_then(
            Condition::Compare(
                Amount::TimesResolvedThisTurn,
                Comparison::Equal,
                Amount::Fixed(1),
            ),
            &gain_life(you(), 1),
        ),
        if_then(
            Condition::Compare(
                Amount::TimesResolvedThisTurn,
                Comparison::Equal,
                Amount::Fixed(2),
            ),
            &draw(you(), 1),
        ),
        if_then(
            Condition::Compare(
                Amount::TimesResolvedThisTurn,
                Comparison::Equal,
                Amount::Fixed(3),
            ),
            &add_counters(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                CounterKind::PlusOne,
                1,
            ),
        ),
    ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
