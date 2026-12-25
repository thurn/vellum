// Generated from the card store by `just card header`: notes go below the end marker.
//! Sunweb {3}{W}
//! Creature — Wall, 5/6
//!
//! Defender (This creature can't attack.)
//! Flying
//! This creature can't block creatures with power 2 or less.
// End of the generated card header.
// Provisional (unread d1a4ee1321ab, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Sunweb
    .keywords(Keywords::DEFENDER.union(Keywords::FLYING))
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::BlocksOnly {
            blockers: Objects::This,
            attackers: &Filter::Not(&power_at_most(2)),
        },
        when: When::AsUsual,
    })])
    .card();
