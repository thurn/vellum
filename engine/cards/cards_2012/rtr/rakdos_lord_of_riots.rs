// Generated from the card store by `just card header`: notes go below the end marker.
//! Rakdos, Lord of Riots {B}{B}{R}{R}
//! Legendary Creature — Demon, 6/6
//!
//! You can't cast Rakdos unless an opponent lost life this turn.
//! Flying, trample
//! Creature spells you cast cost {1} less to cast for each 1 life your opponents have lost this
//! turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use vellum_card::{RuleChange, Span, SpellCost, Tally};

use crate::prelude::*;

pub static CARD: CardDef = Printed::RakdosLordOfRiots
    .keywords(Keywords::FLYING.union(Keywords::TRAMPLE))
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        creature(),
        SpellCost::LessBy(&Amount::Tally(
            Players::EachOpponent,
            Tally::LifeLost,
            Span::ThisTurn,
        )),
    ))])
    .cast_only_if(&Condition::LostLifeThisTurn(Players::EachOpponent))
    .card();
