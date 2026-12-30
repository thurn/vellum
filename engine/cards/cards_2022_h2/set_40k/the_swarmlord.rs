// Generated from the card store by `just card header`: notes go below the end marker.
//! The Swarmlord {3}{G}{U}{R}
//! Legendary Creature — Tyranid, 5/5
//!
//! Rapid Regeneration — The Swarmlord enters with two +1/+1 counters on it for each time you've
//! cast your commander from the command zone this game.
//! Xenos Cunning — Whenever a creature you control with a counter on it dies, draw a card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CASTS: Amount = Amount::CommanderCasts(Players::You);

/// "Whenever a creature you control with a counter on it dies"
const DIES: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        with_any_counter(),
    ])),
);

pub static CARD: CardDef = Printed::TheSwarmlord
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Times(2, &CASTS),
        )),
        Ability::triggered(&DIES).effect(&draw(you(), 1)),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .flavor_words(&[
        FlavorWord::new(0, "Rapid Regeneration"),
        FlavorWord::new(1, "Xenos Cunning"),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
