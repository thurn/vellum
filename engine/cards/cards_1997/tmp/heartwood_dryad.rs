// Generated from the card store by `just card header`: notes go below the end marker.
//! Heartwood Dryad {1}{G}
//! Creature — Dryad, 2/1
//!
//! This creature can block creatures with shadow as though it had shadow.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeartwoodDryad
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::BlocksAsThoughShadow(this()),
        when: When::AsUsual,
    })])
    .card();
