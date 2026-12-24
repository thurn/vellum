// Generated from the card store by `just card header`: notes go below the end marker.
//! Hulking Cyclops {3}{R}{R}
//! Creature — Cyclops, 5/5
//!
//! This creature can't block.
// End of the generated card header.
// Provisional (unread 54c6ad57e1ad, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HulkingCyclops
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Block(Objects::This),
        when: When::Never,
    })])
    .card();
