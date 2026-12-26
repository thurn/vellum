// Generated from the card store by `just card header`: notes go below the end marker.
//! Craven Hulk {3}{R}
//! Creature — Giant Coward, 4/4
//!
//! This creature can't block alone.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CravenHulk
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Alone {
            attack: false,
            block: true,
            creatures: Objects::This,
        },
        when: When::AsUsual,
    })])
    .card();
