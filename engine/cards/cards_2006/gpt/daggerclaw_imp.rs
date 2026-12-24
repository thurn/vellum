// Generated from the card store by `just card header`: notes go below the end marker.
//! Daggerclaw Imp {2}{B}
//! Creature — Imp, 3/1
//!
//! Flying
//! This creature can't block.
// End of the generated card header.
// Provisional (unread 599a6582de2a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DaggerclawImp
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Block(Objects::This),
        when: When::Never,
    })])
    .card();
