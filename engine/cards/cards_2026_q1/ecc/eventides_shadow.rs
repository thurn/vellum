// Generated from the card store by `just card header`: notes go below the end marker.
//! Eventide's Shadow {4}{B}
//! Sorcery
//!
//! Remove any number of counters from among permanents on the battlefield. You draw cards and lose
//! life equal to the number of counters removed this way.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EventidesShadow
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Choice(ChoiceEffect::Counters(CounterChoice::RemoveAnyKindsAmong {
            among: permanents(Filter::Any),
        })),
        with_saved_count(
            &Amount::ThatMany,
            &sequence(&[
                Effect::Draw {
                    player: you(),
                    count: Amount::Carried,
                },
                Effect::LoseLife {
                    player: you(),
                    amount: Amount::Carried,
                },
            ]),
        ),
    ]))])
    .card();
