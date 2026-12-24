// Generated from the card store by `just card header`: notes go below the end marker.
//! Frogtosser Banneret {1}{B}
//! Creature — Goblin Rogue, 1/1
//!
//! Haste
//! Goblin spells and Rogue spells you cast cost {1} less to cast.
// End of the generated card header.
// Provisional (unread 24bfd95d3887, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FrogtosserBanneret
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::AnyOf(&[
            Filter::Subtype(Subtype::Goblin),
            Filter::Subtype(Subtype::Rogue),
        ]),
        SpellCost::Less(1),
    ))])
    .card();
