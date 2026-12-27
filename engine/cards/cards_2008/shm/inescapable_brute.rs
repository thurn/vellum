// Generated from the card store by `just card header`: notes go below the end marker.
//! Inescapable Brute {5}{R}
//! Creature — Giant Warrior, 3/3
//!
//! Wither (This deals damage to creatures in the form of -1/-1 counters.)
//! This creature must be blocked if able.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InescapableBrute
    .keywords(Keywords::WITHER)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::MustBeBlocked(Objects::This),
        when: When::AsUsual,
    })])
    .card();
