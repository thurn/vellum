// Generated from the card store by `just card header`: notes go below the end marker.
//! Tangle Golem {7}
//! Artifact Creature — Golem, 5/4
//!
//! Affinity for Forests (This spell costs {1} less to cast for each Forest you control.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static AFFINITY: RuleChange = RuleChange::costs_less_for_each(&Amount::Count(&permanents(
    Filter::All(&[
        Filter::Subtype(Subtype::Forest),
        Filter::Whose(&Players::You),
    ]),
)));

pub static CARD: CardDef = Printed::TangleGolem
    .abilities(&[Ability::affinity(&AFFINITY)])
    .card();
