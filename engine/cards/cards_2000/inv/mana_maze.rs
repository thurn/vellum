// Generated from the card store by `just card header`: notes go below the end marker.
//! Mana Maze {1}{U}
//! Enchantment
//!
//! Players can't cast spells that share a color with the spell most recently cast this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ManaMaze
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::EachPlayer,
        what: Governed::CastSpells(Filter::SharesColorWithLastSpellCast),
        when: When::Never,
    })])
    .card();
