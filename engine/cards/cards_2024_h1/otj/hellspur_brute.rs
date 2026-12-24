// Generated from the card store by `just card header`: notes go below the end marker.
//! Hellspur Brute {4}{R}
//! Creature — Minotaur Mercenary, 5/4
//!
//! Affinity for outlaws (This spell costs {1} less to cast for each Assassin, Mercenary, Pirate,
//! Rogue, and/or Warlock you control.)
//! Trample
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static AFFINITY_FOR_OUTLAWS: RuleChange =
    RuleChange::costs_less_for_each(&Amount::Count(&permanents(Filter::All(&[
        Filter::OUTLAW,
        yours(),
    ]))));

pub static CARD: CardDef = Printed::HellspurBrute
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::affinity(&AFFINITY_FOR_OUTLAWS)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
