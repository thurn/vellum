// Generated from the card store by `just card header`: notes go below the end marker.
//! That's Rough Buddy {1}{W}
//! Instant — Lesson
//!
//! Put a +1/+1 counter on target creature. Put two +1/+1 counters on that creature instead if a
//! creature left the battlefield under your control this turn.
//! Draw a card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThatsRoughBuddy
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            if_else(
                Condition::Compare(
                    Amount::Tally(Players::You, Tally::CreaturesLeft, Span::ThisTurn),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                &add_counters(target(), CounterKind::PlusOne, 2),
                &add_counters(target(), CounterKind::PlusOne, 1),
            ),
            draw(you(), 1),
        ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop, Join::Stop])
        .refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
