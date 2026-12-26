// Generated from the card store by `just card header`: notes go below the end marker.
//! First Day of Class {1}{R}
//! Instant
//!
//! Whenever a creature you control enters this turn, put a +1/+1 counter on it and it gains haste
//! until end of turn.
//! Learn. (You may reveal a Lesson card you own from outside the game and put it into your hand, or
//! discard a card to draw a card.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FirstDayOfClass
    .abilities(&[
        Ability::spell().effect(&sequence(&[grant_trigger(1), learn()])),
        Ability::triggered(
            &Trigger::of(
                vellum_card::TriggerEvent::Enters,
                vellum_card::Subject::A(creature_you_control()),
            )
            .until(Duration::EndOfTurn),
        )
        .effect(&sequence(&[
            add_counters(that_card(), CounterKind::PlusOne, 1),
            modify(
                that_card(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::EndOfTurn,
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
