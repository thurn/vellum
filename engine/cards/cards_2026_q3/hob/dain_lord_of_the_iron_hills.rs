// Generated from the card store by `just card header`: notes go below the end marker.
//! Dáin, Lord of the Iron Hills {1}{W}
//! Legendary Creature — Dwarf Noble, 2/2
//!
//! Vigilance
//! Storied (If you control three or more artifacts, legendaries, and/or Sagas, you have an enduring
//! story for the rest of the game.)
//! As long as you have an enduring story, creatures can't attack you unless their controller pays
//! {1} for each of those creatures.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DainLordOfTheIronHills
    .keywords(Keywords::STORIED.union(Keywords::VIGILANCE))
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::AttackCost(ManaCost::generic(1)),
        when: When::AsUsual,
    })
    .only_if(&Condition::Holds(
        you(),
        vellum_card::PlayerDesignation::EnduringStory,
    ))])
    .card();
