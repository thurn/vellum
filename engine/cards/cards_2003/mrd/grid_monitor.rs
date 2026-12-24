// Generated from the card store by `just card header`: notes go below the end marker.
//! Grid Monitor {4}
//! Artifact Creature — Construct, 4/6
//!
//! You can't cast creature spells.
// End of the generated card header.
// Provisional (unread 945d20ff135c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GridMonitor
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::CastSpells(Filter::Types(Types::CREATURE)),
        when: When::Never,
    })])
    .card();
