// Generated from the card store by `just card header`: notes go below the end marker.
//! Eon Hub {5}
//! Artifact
//!
//! Players skip their upkeep steps.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EonHub
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::EachPlayer,
        what: Governed::TakeStep(TurnStep::Upkeep),
        when: When::Never,
    })])
    .card();
