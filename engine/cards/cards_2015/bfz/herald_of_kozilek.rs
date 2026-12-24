// Generated from the card store by `just card header`: notes go below the end marker.
//! Herald of Kozilek {1}{U}{R}
//! Creature — Eldrazi Drone, 2/4
//!
//! Devoid (This card has no color.)
//! Colorless spells you cast cost {1} less to cast.
// End of the generated card header.
// Phase draft c7525aa14eb2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeraldOfKozilek
    .keywords(Keywords::DEVOID)
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::Colorless,
        SpellCost::Less(1),
    ))])
    .card();
