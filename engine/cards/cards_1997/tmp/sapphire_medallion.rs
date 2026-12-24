// Generated from the card store by `just card header`: notes go below the end marker.
//! Sapphire Medallion {2}
//! Artifact
//!
//! Blue spells you cast cost {1} less to cast.
// End of the generated card header.
// Provisional (unread 8ab7f768c5fe, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SapphireMedallion
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::Colors(Colors::BLUE),
        SpellCost::Less(1),
    ))])
    .card();
