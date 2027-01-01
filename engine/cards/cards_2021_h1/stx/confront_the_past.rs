// Generated from the card store by `just card header`: notes go below the end marker.
//! Confront the Past {X}{B}
//! Sorcery — Lesson
//!
//! Choose one —
//! • Return target planeswalker card with mana value X or less from your graveyard to the
//! battlefield.
//! • Remove twice X loyalty counters from target planeswalker an opponent controls.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ConfrontThePast
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &return_to_battlefield(target()),
            &[TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::PLANESWALKER),
                    Filter::Whose(&Players::You),
                    mana_value_at_most_x(),
                ]),
            )],
        ),
        Mode::new(
            &Effect::Counters(CounterEffect::RemoveCounters {
                objects: target(),
                kind: Some(CounterKind::Loyalty),
                count: Amount::Times(2, &Amount::X),
                up_to: false,
            }),
            &[TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::PLANESWALKER),
                Filter::Whose(&Players::EachOpponent),
            ]))],
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
