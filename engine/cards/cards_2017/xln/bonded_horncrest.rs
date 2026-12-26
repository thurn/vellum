// Generated from the card store by `just card header`: notes go below the end marker.
//! Bonded Horncrest {3}{R}
//! Creature — Dinosaur, 5/5
//!
//! This creature can't attack or block alone.
// End of the generated card header.
// Provisional (unread d8ad9fa26aef, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BondedHorncrest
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
