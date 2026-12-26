// Generated from the card store by `just card header`: notes go below the end marker.
//! Vampire Socialite {B}{R}
//! Creature — Vampire Noble, 2/2
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! When this creature enters, if an opponent lost life this turn, put a +1/+1 counter on each other
//! Vampire you control.
//! As long as an opponent lost life this turn, each other Vampire you control enters with an
//! additional +1/+1 counter on it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const BLED: Condition = Condition::Compare(
    Amount::Tally(Players::EachOpponent, Tally::LifeLost, Span::ThisTurn),
    Comparison::AtLeast,
    Amount::Fixed(1),
);
static OTHER_VAMPIRES: Filter = Filter::All(&[
    Filter::Subtype(Subtype::Vampire),
    Filter::Whose(&Players::You),
]);
pub static CARD: CardDef = Printed::VampireSocialite
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&BLED)
            .effect(&add_counters(
                Objects::Other(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Vampire),
                    Filter::Whose(&Players::You),
                ]))),
                CounterKind::PlusOne,
                1,
            )),
        Ability::replacing(&Replacement::others_enter_with_counters(
            &OTHER_VAMPIRES,
            CounterKind::PlusOne,
            &Amount::Fixed(1),
        ))
        .only_if(&BLED),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
