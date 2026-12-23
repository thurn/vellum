// Generated from the card store by `just card header`: notes go below the end marker.
//! Travel the Overworld {5}{U}{U}
//! Sorcery
//!
//! Affinity for Towns (This spell costs {1} less to cast for each Town you control.)
//! Draw four cards.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TravelTheOverworld
    .abilities(&[
        Ability::affinity(&RuleChange::costs_less_for_each(&Amount::Count(
            &permanents(Filter::All(&[Filter::Subtype(Subtype::Town), yours()])),
        ))),
        Ability::spell().effect(&draw(you(), 4)),
    ])
    .card();
