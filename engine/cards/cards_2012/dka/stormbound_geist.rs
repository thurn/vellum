// Generated from the card store by `just card header`: notes go below the end marker.
//! Stormbound Geist {1}{U}{U}
//! Creature — Spirit, 2/2
//!
//! Flying
//! This creature can block only creatures with flying.
//! Undying (When this creature dies, if it had no +1/+1 counters on it, return it to the
//! battlefield under its owner's control with a +1/+1 counter on it.)
// End of the generated card header.
// Provisional (unread d96036f3feea, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StormboundGeist
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BlocksOnly {
                blockers: Objects::This,
                attackers: &Filter::Keywords(Keywords::FLYING),
            },
            when: When::AsUsual,
        }),
        Ability::undying(),
    ])
    .card();
