// Generated from the card store by `just card header`: notes go below the end marker.
//! Hushwing Gryff {2}{W}
//! Creature — Hippogriff, 2/1
//!
//! Flash
//! Flying
//! Creatures entering don't cause abilities to trigger.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HushwingGryff
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::EnteringCausesNoTriggers(creature()),
        when: When::AsUsual,
    })])
    .card();
