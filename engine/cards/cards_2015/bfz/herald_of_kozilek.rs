// Generated from the card store by `just card header`: notes go below the end marker.
//! Herald of Kozilek {1}{U}{R}
//! Creature — Eldrazi Drone, 2/4
//!
//! Devoid (This card has no color.)
//! Colorless spells you cast cost {1} less to cast.
// End of the generated card header.
// Provisional (unread c7525aa14eb2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeraldOfKozilek
    .keywords(Keywords::DEVOID)
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::Colorless,
        SpellCost::Less(1),
    ))])
    .card();
