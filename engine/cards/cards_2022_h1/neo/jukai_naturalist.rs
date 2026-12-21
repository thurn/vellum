// Generated from the card store by `just card header`: notes go below the end marker.
//! Jukai Naturalist {G}{W}
//! Enchantment Creature — Human Monk, 2/2
//!
//! Lifelink
//! Enchantment spells you cast cost {1} less to cast.
// End of the generated card header.
// Phase draft ab08e9e148d8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JukaiNaturalist
    .keywords(Keywords::LIFELINK)
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::Types(Types::ENCHANTMENT),
        SpellCost::Less(1),
    ))])
    .card();
