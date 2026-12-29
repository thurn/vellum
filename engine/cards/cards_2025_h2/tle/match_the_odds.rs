// Generated from the card store by `just card header`: notes go below the end marker.
//! Match the Odds {2}{G}
//! Sorcery — Lesson
//!
//! Create a 1/1 white Ally creature token. Put a +1/+1 counter on it for each creature your
//! opponents control.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Match the Odds
static ALLY: CardDef = Token::AllyToken.card();

pub static CARD: CardDef = Printed::MatchTheOdds
    .abilities(&[Ability::spell().effect(&sequence(&[
        create_tokens(you(), &ALLY, 1),
        Effect::AddCounters {
            objects: those(),
            kind: CounterKind::PlusOne,
            count: Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]))),
        },
    ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card()
    .creating(&[&ALLY]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
