// Generated from the card store by `just card header`: notes go below the end marker.
//! Haunting Figment {1}{U}
//! Creature — Illusion, 2/1
//!
//! Vigilance
//! This creature can't be blocked as long as you've cast an instant or sorcery spell this turn.
// End of the generated card header.
// Provisional (unread 63043e834c96, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HauntingFigment
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::BeBlocked(Objects::This),
        when: When::AsUsual,
    })
    .only_if(&Condition::CastSpellThisTurn(
        Players::You,
        &Filter::AnyOf(&[Filter::Types(Types::INSTANT), Filter::Types(Types::SORCERY)]),
    ))])
    .card();
