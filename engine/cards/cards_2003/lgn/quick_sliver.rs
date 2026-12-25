// Generated from the card store by `just card header`: notes go below the end marker.
//! Quick Sliver {1}{G}
//! Creature — Sliver, 1/1
//!
//! Flash
//! Any player may cast Sliver spells as though they had flash.
// End of the generated card header.
// Provisional (unread 36615ed85bdd, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::QuickSliver
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::EachPlayer,
        what: Governed::CastSpells(Filter::Subtype(Subtype::Sliver)),
        when: When::AsInstant,
    })])
    .card();
