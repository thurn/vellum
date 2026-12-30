// Generated from the card store by `just card header`: notes go below the end marker.
//! Theoretical Duplication {2}{U}
//! Instant
//!
//! Whenever a nontoken creature an opponent controls enters this turn, create a token that's a copy
//! of that creature.
// End of the generated card header.

use crate::prelude::*;

const THEIR_CREATURE_ENTERS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        creature(),
        nontoken(),
        Filter::Whose(&Players::EachOpponent),
    ])),
)
.until(Duration::EndOfTurn);

pub static CARD: CardDef = Printed::TheoreticalDuplication
    .abilities(&[
        Ability::spell().effect(&grant_trigger(1)),
        Ability::triggered(&THEIR_CREATURE_ENTERS)
            .effect(&create_copy(you(), Objects::TriggeredOn)),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
