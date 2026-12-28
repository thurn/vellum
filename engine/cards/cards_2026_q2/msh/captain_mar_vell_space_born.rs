// Generated from the card store by `just card header`: notes go below the end marker.
//! Captain Mar-Vell, Space-Born {4}{W}
//! Legendary Creature — Kree Soldier Hero, 4/4
//!
//! Flying, vigilance
//! Cosmic Awareness — As long as an opponent has cast a spell this turn, you may cast spells as
//! though they had flash.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CaptainMarVellSpaceBorn
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::CastSpells(Filter::Any),
        when: When::AsInstant,
    })
    .only_if(&Condition::CastSpellThisTurn(
        Players::EachOpponent,
        &Filter::Any,
    ))])
    .flavor_words(&[FlavorWord::new(0, "Cosmic Awareness")])
    .card();
