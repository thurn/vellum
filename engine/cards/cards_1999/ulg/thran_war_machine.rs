// Generated from the card store by `just card header`: notes go below the end marker.
//! Thran War Machine {4}
//! Artifact Creature — Construct, 4/5
//!
//! Echo {4} (At the beginning of your upkeep, if this came under your control since the beginning
//! of your last upkeep, sacrifice it unless you pay its echo cost.)
//! This creature attacks each combat if able.
// End of the generated card header.
// Provisional (unread 8caa549d0cab, rulings, ui): `just set debt` says what is left to settle.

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
