// Generated from the card store by `just card header`: notes go below the end marker.
//! Wraith, Vicious Vigilante {1}{W}{U}
//! Legendary Creature — Human Detective Hero, 1/1
//!
//! Double strike
//! Fear Gas — Wraith can't be blocked.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WraithViciousVigilante
    .keywords(Keywords::DOUBLE_STRIKE)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::BeBlocked(Objects::This),
        when: When::AsUsual,
    })])
    .flavor_words(&[FlavorWord::new(0, "Fear Gas")])
    .card();
