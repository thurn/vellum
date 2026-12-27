// Generated from the card store by `just card header`: notes go below the end marker.
//! Mindlock Orb {3}{U}
//! Artifact
//!
//! Players can't search libraries.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MindlockOrb
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::EachPlayer,
        what: Governed::SearchLibraries,
        when: When::Never,
    })])
    .card();
