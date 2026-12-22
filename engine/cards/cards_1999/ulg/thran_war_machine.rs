// Generated from the card store by `just card header`: notes go below the end marker.
//! Thran War Machine {4}
//! Artifact Creature — Construct, 4/5
//!
//! Echo {4} (At the beginning of your upkeep, if this came under your control since the beginning
//! of your last upkeep, sacrifice it unless you pay its echo cost.)
//! This creature attacks each combat if able.
// End of the generated card header.
// Phase draft 8caa549d0cab: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThranWarMachine
    .abilities(&[
        Ability::echo(mana("{4}")),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustAttack(Objects::This),
            when: When::AsUsual,
        }),
    ])
    .card();
