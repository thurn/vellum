// Generated from the card store by `just card header`: notes go below the end marker.
//! Spire Golem {6}
//! Artifact Creature — Golem, 2/4
//!
//! Affinity for Islands (This spell costs {1} less to cast for each Island you control.)
//! Flying
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static AFFINITY: RuleChange = RuleChange::costs_less_for_each(&Amount::Count(&permanents(
    Filter::All(&[
        Filter::Subtype(Subtype::Island),
        Filter::Whose(&Players::You),
    ]),
)));

pub static CARD: CardDef = Printed::SpireGolem
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::affinity(&AFFINITY)])
    .card();
