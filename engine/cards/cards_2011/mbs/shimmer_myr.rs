// Generated from the card store by `just card header`: notes go below the end marker.
//! Shimmer Myr {3}
//! Artifact Creature — Myr, 2/2
//!
//! Flash
//! You may cast artifact spells as though they had flash.
// End of the generated card header.
// Provisional (unread 7637a7485fad, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShimmerMyr
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::CastSpells(Filter::Types(Types::ARTIFACT)),
        when: When::AsInstant,
    })])
    .card();
