// Generated from the card store by `just card header`: notes go below the end marker.
//! Lodestone Golem {4}
//! Artifact Creature — Golem, 5/3
//!
//! Nonartifact spells cost {1} more to cast.
// End of the generated card header.
// Provisional (unread 1910e60fdaa4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LodestoneGolem
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::EachPlayer,
        Filter::Not(&Filter::Types(Types::ARTIFACT)),
        SpellCost::More(1),
    ))])
    .card();
