// Generated from the card store by `just card header`: notes go below the end marker.
//! Selesnya Sagittars {3}{G}{W}
//! Creature — Elf Archer, 2/5
//!
//! Reach (This creature can block creatures with flying.)
//! This creature can block an additional creature each combat.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SelesnyaSagittars
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BlockAdditional(Objects::This, 1),
            when: When::AsUsual,
        }),
    ])
    .card();
