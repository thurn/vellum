// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Brawler {2}{R}
//! Creature — Goblin Warrior, 2/2
//!
//! First strike
//! This creature can't be equipped.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinBrawler
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::OfPermanents {
            permanents: Objects::This,
            rule: PermanentRule::CantBeEquipped,
        },
        when: When::AsUsual,
    })])
    .card();
