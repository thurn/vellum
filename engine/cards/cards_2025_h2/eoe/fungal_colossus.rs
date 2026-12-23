// Generated from the card store by `just card header`: notes go below the end marker.
//! Fungal Colossus {6}{G}
//! Creature — Fungus Beast, 5/5
//!
//! This spell costs {X} less to cast, where X is the number of differently named lands you control.
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "This spell costs {X} less to cast, where X is the number of differently named lands you
/// control."
static LESS: RuleChange = RuleChange::costs_less_for_each(&Amount::Distinct(
    Quality::Name,
    &permanents(Filter::All(&[land(), yours()])),
));

pub static CARD: CardDef = Printed::FungalColossus
    .abilities(&[Ability::rule_change(&LESS).on_the_stack()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
