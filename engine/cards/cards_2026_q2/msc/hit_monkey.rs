// Generated from the card store by `just card header`: notes go below the end marker.
//! Hit-Monkey {3}{G}
//! Legendary Creature — Monkey Assassin, 3/3
//!
//! This spell can't be countered.
//! Reach, vigilance, deathtouch, hexproof, haste
// End of the generated card header.
// Provisional (unread 06c5460cf886, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HitMonkey
    .keywords(
        Keywords::DEATHTOUCH
            .union(Keywords::HASTE)
            .union(Keywords::HEXPROOF)
            .union(Keywords::REACH)
            .union(Keywords::VIGILANCE),
    )
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::EachPlayer,
        what: Governed::Counter(Objects::This),
        when: When::Never,
    })])
    .card();
