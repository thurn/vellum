// Generated from the card store by `just card header`: notes go below the end marker.
//! Aesthir Glider {3}
//! Artifact Creature — Bird Construct, 2/1
//!
//! Flying
//! This creature can't block.
// End of the generated card header.
// Provisional (unread 106d1f43cad6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AesthirGlider
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Block(Objects::This),
        when: When::Never,
    })])
    .card();
