// Generated from the card store by `just card header`: notes go below the end marker.
//! Final-Word Phantom {2}{U}
//! Creature — Spirit Detective, 1/4
//!
//! Flash
//! Flying
//! During each opponent's end step, you may cast spells as though they had flash.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FinalWordPhantom
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::CastSpells(Filter::Any),
        when: When::AsInstant,
    })
    .only_if(&during(
        Some(Players::EachOpponent),
        TurnPoint::Step(TurnStep::End),
    ))])
    .card();
