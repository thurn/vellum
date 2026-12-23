// Generated from the card store by `just card header`: notes go below the end marker.
//! Vedalken Orrery {4}
//! Artifact
//!
//! You may cast spells as though they had flash.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VedalkenOrrery
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::CastSpells(Filter::Any),
        when: When::AsInstant,
    })])
    .card();
