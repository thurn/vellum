// Generated from the card store by `just card header`: notes go below the end marker.
//! Azure Fleet Admiral {3}{U}
//! Creature — Human Pirate, 3/3
//!
//! When this creature enters, you become the monarch.
//! This creature can't be blocked by creatures the monarch controls.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AzureFleetAdmiral
    .abilities(&[
        when_enters(&become_monarch(you())),
        // Only the defending player's creatures can block it, so "creatures the monarch controls"
        // matters exactly while the defending player is the monarch.
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BeBlocked(Objects::This),
            when: When::AsUsual,
        })
        .only_if(&Condition::Holds(
            Players::DefendingPlayer,
            PlayerDesignation::Monarch,
        )),
    ])
    .card()
    .creating(&[&crate::designations::THE_MONARCH]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
