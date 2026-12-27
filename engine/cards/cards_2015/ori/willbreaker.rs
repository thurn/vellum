// Generated from the card store by `just card header`: notes go below the end marker.
//! Willbreaker {3}{U}{U}
//! Creature — Human Wizard, 2/3
//!
//! Whenever a creature an opponent controls becomes the target of a spell or ability you control,
//! gain control of that creature for as long as you control this creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::Willbreaker
    .abilities(&[Ability::triggered(
        &Trigger::of(
            TriggerEvent::BecomesTarget,
            Subject::A(Filter::All(&[
                creature(),
                Filter::Whose(&Players::EachOpponent),
            ])),
        )
        .whose(Players::You),
    )
    .effect(&modify(
        that_card(),
        &[Modification::Control],
        Duration::WhileSource(SourceBound::YOU_CONTROL),
    ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
