// Generated from the card store by `just card header`: notes go below the end marker.
//! Ochran Assassin {1}{B}{G}
//! Creature — Elf Assassin, 1/1
//!
//! Deathtouch
//! All creatures able to block this creature do so.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OchranAssassin
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::MustBlock(Objects::This),
        when: When::AsUsual,
    })])
    .card();
