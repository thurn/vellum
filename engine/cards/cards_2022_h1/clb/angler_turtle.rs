// Generated from the card store by `just card header`: notes go below the end marker.
//! Angler Turtle {5}{U}{U}
//! Creature — Turtle, 5/7
//!
//! Hexproof
//! Creatures your opponents control attack each combat if able.
// End of the generated card header.
// Provisional (unread 0f8f169662ff, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AnglerTurtle
    .keywords(Keywords::HEXPROOF)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::MustAttack(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::EachOpponent),
        ]))),
        when: When::AsUsual,
    })])
    .card();
