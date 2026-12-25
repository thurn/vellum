// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghostly Prison {2}{W}
//! Enchantment
//!
//! Creatures can't attack you unless their controller pays {2} for each creature they control
//! that's attacking you.
// End of the generated card header.
// Provisional (unread 3ec5ec20ffb0, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GhostlyPrison
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::AttackCost(ManaCost::generic(2)),
        when: When::AsUsual,
    })])
    .card();
