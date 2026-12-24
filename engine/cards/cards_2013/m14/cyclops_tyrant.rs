// Generated from the card store by `just card header`: notes go below the end marker.
//! Cyclops Tyrant {5}{R}
//! Creature — Cyclops, 3/4
//!
//! Intimidate (This creature can't be blocked except by artifact creatures and/or creatures that
//! share a color with it.)
//! This creature can't block creatures with power 2 or less.
// End of the generated card header.
// Provisional (unread f0e8f940af06, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CyclopsTyrant
    .keywords(Keywords::INTIMIDATE)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::BlocksOnly {
            blockers: Objects::This,
            attackers: &Filter::Not(&power_at_most(2)),
        },
        when: When::AsUsual,
    })])
    .card();
