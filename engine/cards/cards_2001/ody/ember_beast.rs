// Generated from the card store by `just card header`: notes go below the end marker.
//! Ember Beast {2}{R}
//! Creature — Beast, 3/4
//!
//! This creature can't attack or block alone.
// End of the generated card header.
// Provisional (unread e5dad0559427, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EmberBeast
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
