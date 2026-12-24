// Generated from the card store by `just card header`: notes go below the end marker.
//! Scavenging Scarab {3}{B}
//! Creature — Insect, 3/3
//!
//! This creature can't block.
// End of the generated card header.
// Provisional (unread 05bf6c2bc374, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScavengingScarab
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Block(Objects::This),
        when: When::Never,
    })])
    .card();
