// Generated from the card store by `just card header`: notes go below the end marker.
//! Jukai Naturalist {G}{W}
//! Enchantment Creature — Human Monk, 2/2
//!
//! Lifelink
//! Enchantment spells you cast cost {1} less to cast.
// End of the generated card header.
// Provisional (unread ab08e9e148d8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JukaiNaturalist
    .keywords(Keywords::LIFELINK)
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::Types(Types::ENCHANTMENT),
        SpellCost::Less(1),
    ))])
    .card();
