// Generated from the card store by `just card header`: notes go below the end marker.
//! Manticore Eternal {3}{R}{R}
//! Creature — Zombie Manticore, 5/4
//!
//! Afflict 3 (Whenever this creature becomes blocked, defending player loses 3 life.)
//! This creature attacks each combat if able.
// End of the generated card header.
// Phase draft d12d1061e2b6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ManticoreEternal
    .abilities(&[
        Ability::afflict(3),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustAttack(Objects::This),
            when: When::AsUsual,
        }),
    ])
    .card();
