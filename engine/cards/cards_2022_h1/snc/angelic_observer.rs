// Generated from the card store by `just card header`: notes go below the end marker.
//! Angelic Observer {5}{W}
//! Creature — Angel Advisor, 3/3
//!
//! Affinity for Citizens (This spell costs {1} less to cast for each Citizen you control.)
//! Flying
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static AFFINITY_FOR_CITIZENS: RuleChange =
    RuleChange::costs_less_for_each(&Amount::Count(&permanents(Filter::All(&[
        Filter::Subtype(Subtype::Citizen),
        yours(),
    ]))));

pub static CARD: CardDef = Printed::AngelicObserver
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::affinity(&AFFINITY_FOR_CITIZENS)])
    .card();
