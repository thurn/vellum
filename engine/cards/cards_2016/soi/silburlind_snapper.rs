// Generated from the card store by `just card header`: notes go below the end marker.
//! Silburlind Snapper {5}{U}
//! Creature — Turtle, 6/6
//!
//! This creature can't attack unless you've cast a noncreature spell this turn.
// End of the generated card header.
// Provisional (unread 70d1774a0a2f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SilburlindSnapper
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Attack(Objects::This),
        when: When::Never,
    })
    .only_if(&Condition::Not(&Condition::CastSpellThisTurn(
        Players::You,
        &Filter::Not(&Filter::Types(Types::CREATURE)),
    )))])
    .card();
