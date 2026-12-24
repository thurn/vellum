// Generated from the card store by `just card header`: notes go below the end marker.
//! Ashenmoor Gouger {B/R}{B/R}{B/R}
//! Creature — Elemental Warrior, 4/4
//!
//! This creature can't block.
// End of the generated card header.
// Provisional (unread 2c19957e08a1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AshenmoorGouger
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Block(Objects::This),
        when: When::Never,
    })])
    .card();
