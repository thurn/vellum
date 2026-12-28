// Generated from the card store by `just card header`: notes go below the end marker.
//! Oxidda Golem {6}
//! Artifact Creature — Golem, 3/2
//!
//! Affinity for Mountains (This spell costs {1} less to cast for each Mountain you control.)
//! Haste
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OxiddaGolem
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::affinity(&RuleChange::costs_less_for_each(
        &Amount::Count(&permanents(Filter::All(&[
            Filter::Subtype(Subtype::Mountain),
            Filter::Whose(&Players::You),
        ]))),
    ))])
    .card();
