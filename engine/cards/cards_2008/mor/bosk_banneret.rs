// Generated from the card store by `just card header`: notes go below the end marker.
//! Bosk Banneret {1}{G}
//! Creature — Treefolk Shaman, 1/3
//!
//! Treefolk spells and Shaman spells you cast cost {1} less to cast.
// End of the generated card header.
// Provisional (unread ae5157089c85, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BoskBanneret
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::AnyOf(&[
            Filter::Subtype(Subtype::Treefolk),
            Filter::Subtype(Subtype::Shaman),
        ]),
        SpellCost::Less(1),
    ))])
    .card();
