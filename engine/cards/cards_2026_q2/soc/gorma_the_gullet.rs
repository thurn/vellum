// Generated from the card store by `just card header`: notes go below the end marker.
//! Gorma, the Gullet {1}{B}{G}
//! Legendary Creature — Pest Frog, 1/1
//!
//! Lifelink
//! Whenever another creature you control dies, put a +1/+1 counter on Gorma.
//! Nontoken creatures you control enter with an additional +1/+1 counter on them for each creature
//! that died under your control this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::GormaTheGullet
    .keywords(Keywords::LIFELINK)
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::replacing(&Replacement::others_enter_with_counters(
            &Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                nontoken(),
            ]),
            CounterKind::PlusOne,
            &Amount::Tally(Players::You, Tally::CreaturesDied, Span::ThisTurn),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
