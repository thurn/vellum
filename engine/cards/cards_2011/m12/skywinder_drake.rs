// Generated from the card store by `just card header`: notes go below the end marker.
//! Skywinder Drake {2}{U}
//! Creature — Drake, 3/1
//!
//! Flying
//! This creature can block only creatures with flying.
// End of the generated card header.
// Provisional (unread f63581b5b5f5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkywinderDrake
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::BlocksOnly {
            blockers: Objects::This,
            attackers: &Filter::Keywords(Keywords::FLYING),
        },
        when: When::AsUsual,
    })])
    .card();
