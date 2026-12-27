// Generated from the card store by `just card header`: notes go below the end marker.
//! Bonded Construct {1}
//! Artifact Creature — Construct, 2/1
//!
//! This creature can't attack alone.
// End of the generated card header.
// Provisional (unread 9aa5741222b2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BondedConstruct
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Alone {
            attack: true,
            block: false,
            creatures: Objects::This,
        },
        when: When::AsUsual,
    })])
    .card();
