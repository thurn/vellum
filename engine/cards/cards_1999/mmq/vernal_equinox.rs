// Generated from the card store by `just card header`: notes go below the end marker.
//! Vernal Equinox {3}{G}
//! Enchantment
//!
//! Any player may cast creature and enchantment spells as though they had flash.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VernalEquinox
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::EachPlayer,
        what: Governed::CastSpells(Filter::Types(Types::CREATURE.union(Types::ENCHANTMENT))),
        when: When::AsInstant,
    })])
    .card();
