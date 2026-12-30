// Generated from the card store by `just card header`: notes go below the end marker.
//! Seeker of Slaanesh {3}{R}
//! Creature — Demon, 3/3
//!
//! Haste
//! Allure of Slaanesh — Each opponent must attack with at least one creature each combat if able.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeekerOfSlaanesh
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::EachOpponent,
        what: Governed::AtLeastOneAttacker,
        when: When::AsUsual,
    })])
    .flavor_words(&[FlavorWord::new(0, "Allure of Slaanesh")])
    .card();
