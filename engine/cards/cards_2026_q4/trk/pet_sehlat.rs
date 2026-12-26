// Generated from the card store by `just card header`: notes go below the end marker.
//! Pet Sehlat {2}{W}
//! Creature — Bear, 4/3
//!
//! This creature can't attack alone.
// End of the generated card header.
// Provisional (unread d770b22159cf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PetSehlat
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
