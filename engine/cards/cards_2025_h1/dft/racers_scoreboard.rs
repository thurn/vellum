// Generated from the card store by `just card header`: notes go below the end marker.
//! Racers' Scoreboard {4}
//! Artifact
//!
//! Start your engines! (If you have no speed, it starts at 1. It increases once on each of your
//! turns when an opponent loses life. Max speed is 4.)
//! When this artifact enters, draw two cards, then discard a card.
//! Max speed — Spells you cast cost {1} less to cast.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RacersScoreboard
    .abilities(&[
        Ability::start_your_engines(),
        when_enters(&sequence(&[draw(you(), 2), discard(you(), 1)])),
        Ability::max_speed(Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::Less(1),
        ))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
