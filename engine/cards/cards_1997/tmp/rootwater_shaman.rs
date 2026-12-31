// Generated from the card store by `just card header`: notes go below the end marker.
//! Rootwater Shaman {2}{U}
//! Creature — Merfolk Shaman, 2/2
//!
//! You may cast Aura spells with enchant creature as though they had flash.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RootwaterShaman
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::CastSpells(Filter::All(&[
            Filter::Subtype(Subtype::Aura),
            Filter::EnchantsCreature,
        ])),
        when: When::AsInstant,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
