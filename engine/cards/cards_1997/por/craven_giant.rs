// Generated from the card store by `just card header`: notes go below the end marker.
//! Craven Giant {2}{R}
//! Creature — Giant, 4/1
//!
//! This creature can't block.
// End of the generated card header.
// Provisional (unread 0c25a76f2eb5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CravenGiant
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Block(Objects::This),
        when: When::Never,
    })])
    .card();
