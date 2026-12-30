// Generated from the card store by `just card header`: notes go below the end marker.
//! Crawlspace {3}
//! Artifact
//!
//! No more than two creatures can attack you each combat.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Crawlspace
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::EachPlayer,
        what: Governed::AttackLimitAgainst(Players::You, 2),
        when: When::AsUsual,
    })])
    .card();
