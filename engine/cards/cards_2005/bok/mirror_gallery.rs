// Generated from the card store by `just card header`: notes go below the end marker.
//! Mirror Gallery {5}
//! Artifact
//!
//! The "legend rule" doesn't apply.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MirrorGallery
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::LegendRule(permanents(Filter::Any)),
        when: When::Never,
    })])
    .card();
