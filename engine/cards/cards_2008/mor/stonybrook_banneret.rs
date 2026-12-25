// Generated from the card store by `just card header`: notes go below the end marker.
//! Stonybrook Banneret {1}{U}
//! Creature — Merfolk Wizard, 1/1
//!
//! Islandwalk (This creature can't be blocked as long as defending player controls an Island.)
//! Merfolk spells and Wizard spells you cast cost {1} less to cast.
// End of the generated card header.
// Provisional (unread 0e82416200f6, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StonybrookBanneret
    .keywords(Keywords::ISLANDWALK)
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::AnyOf(&[
            Filter::Subtype(Subtype::Merfolk),
            Filter::Subtype(Subtype::Wizard),
        ]),
        SpellCost::Less(1),
    ))])
    .card();
