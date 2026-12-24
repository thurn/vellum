// Generated from the card store by `just card header`: notes go below the end marker.
//! Vampire Interloper {1}{B}
//! Creature — Vampire Scout, 2/1
//!
//! Flying
//! This creature can't block.
// End of the generated card header.
// Provisional (unread 15f49936d5b0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VampireInterloper
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Block(Objects::This),
        when: When::Never,
    })])
    .card();
