// Generated from the card store by `just card header`: notes go below the end marker.
//! Ogre Taskmaster {3}{R}
//! Creature — Ogre, 4/3
//!
//! This creature can't block.
// End of the generated card header.
// Provisional (unread 2514fc46af45, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OgreTaskmaster
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Block(Objects::This),
        when: When::Never,
    })])
    .card();
