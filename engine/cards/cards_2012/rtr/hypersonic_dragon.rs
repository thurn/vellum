// Generated from the card store by `just card header`: notes go below the end marker.
//! Hypersonic Dragon {3}{U}{R}
//! Creature — Dragon, 4/4
//!
//! Flying, haste
//! You may cast sorcery spells as though they had flash. (You may cast them any time you could cast
//! an instant.)
// End of the generated card header.
// Provisional (unread 6944b4d1afd1, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HypersonicDragon
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::CastSpells(Filter::Types(Types::SORCERY)),
        when: When::AsInstant,
    })])
    .card();
