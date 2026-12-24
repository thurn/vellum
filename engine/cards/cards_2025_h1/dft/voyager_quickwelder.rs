// Generated from the card store by `just card header`: notes go below the end marker.
//! Voyager Quickwelder {2}{W}
//! Artifact Creature — Robot Artificer, 2/4
//!
//! Artifact spells you cast cost {1} less to cast.
// End of the generated card header.
// Provisional (unread abc77d080395, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VoyagerQuickwelder
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::Types(Types::ARTIFACT),
        SpellCost::Less(1),
    ))])
    .card();
