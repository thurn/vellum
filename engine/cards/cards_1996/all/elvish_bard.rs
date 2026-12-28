// Generated from the card store by `just card header`: notes go below the end marker.
//! Elvish Bard {3}{G}{G}
//! Creature — Elf Shaman Bard, 2/4
//!
//! All creatures able to block this creature do so.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElvishBard
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::MustBlock(Objects::This),
        when: When::AsUsual,
    })])
    .card();
