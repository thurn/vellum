// Generated from the card store by `just card header`: notes go below the end marker.
//! Razor Golem {6}
//! Artifact Creature — Golem, 3/4
//!
//! Affinity for Plains (This spell costs {1} less to cast for each Plains you control.)
//! Vigilance
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RazorGolem
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::affinity(&RuleChange::costs_less_for_each(
        &Amount::Count(&permanents(Filter::All(&[
            Filter::Subtype(Subtype::Plains),
            Filter::Whose(&Players::You),
        ]))),
    ))])
    .card();
