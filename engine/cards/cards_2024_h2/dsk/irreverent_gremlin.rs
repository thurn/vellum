// Generated from the card store by `just card header`: notes go below the end marker.
//! Irreverent Gremlin {1}{R}
//! Creature — Gremlin, 2/2
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! Whenever another creature you control with power 2 or less enters, you may discard a card. If
//! you do, draw a card. Do this only once each turn.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IrreverentGremlin
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::triggered(&Trigger::of(
        TriggerEvent::Enters,
        vellum_card::Subject::Another(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            power_at_most(2),
        ])),
    ))
    .effect(&sequence(&[
        may(you(), &discard(you(), 1)),
        if_then(if_you_do(), &draw(you(), 1)),
    ]))
    .do_only_once_each_turn()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
