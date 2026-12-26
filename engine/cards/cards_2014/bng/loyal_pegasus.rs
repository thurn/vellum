// Generated from the card store by `just card header`: notes go below the end marker.
//! Loyal Pegasus {W}
//! Creature — Pegasus, 2/1
//!
//! Flying
//! This creature can't attack or block alone.
// End of the generated card header.
// Provisional (unread 1f1e2af0cafc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LoyalPegasus
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Alone {
            attack: true,
            block: true,
            creatures: Objects::This,
        },
        when: When::AsUsual,
    })])
    .card();
