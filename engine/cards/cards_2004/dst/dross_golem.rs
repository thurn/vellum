// Generated from the card store by `just card header`: notes go below the end marker.
//! Dross Golem {5}
//! Artifact Creature — Golem, 3/2
//!
//! Affinity for Swamps (This spell costs {1} less to cast for each Swamp you control.)
//! Fear (This creature can't be blocked except by artifact creatures and/or black creatures.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DrossGolem
    .keywords(Keywords::FEAR)
    .abilities(&[Ability::affinity(&RuleChange::costs_less_for_each(
        &Amount::Count(&permanents(Filter::All(&[
            Filter::Subtype(Subtype::Swamp),
            Filter::Whose(&Players::You),
        ]))),
    ))])
    .card();
