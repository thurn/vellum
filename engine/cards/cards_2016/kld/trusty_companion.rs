// Generated from the card store by `just card header`: notes go below the end marker.
//! Trusty Companion {1}{W}
//! Creature — Hyena, 3/2
//!
//! Vigilance
//! This creature can't attack alone.
// End of the generated card header.
// Provisional (unread 9ac04a553b81, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TrustyCompanion
    .keywords(Keywords::VIGILANCE)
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
