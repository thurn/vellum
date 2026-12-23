// Generated from the card store by `just card header`: notes go below the end marker.
//! Huskburster Swarm {7}{B}
//! Creature — Elemental Insect, 6/6
//!
//! This spell costs {1} less to cast for each creature card you own in exile and in your graveyard.
//! Menace, deathtouch
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static LESS: RuleChange = RuleChange::costs_less_for_each(&Amount::Count(&Objects::And(
    &cards_in(Zone::Graveyard, &Players::You, creature()),
    &Objects::All {
        zone: Zone::Exile,
        filter: Filter::All(&[creature(), Filter::Owned(&Players::You)]),
    },
)));

pub static CARD: CardDef = Printed::HuskbursterSwarm
    .keywords(Keywords::MENACE.union(Keywords::DEATHTOUCH))
    .abilities(&[Ability::rule_change(&LESS).on_the_stack()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
