// Generated from the card store by `just card header`: notes go below the end marker.
//! Entourage of Trest {4}{G}
//! Creature — Elf Soldier, 4/4
//!
//! When this creature enters, you become the monarch.
//! This creature can block an additional creature each combat as long as you're the monarch.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static YOU_ARE_MONARCH: Condition = Condition::Holds(Players::You, PlayerDesignation::Monarch);

pub static CARD: CardDef = Printed::EntourageOfTrest
    .abilities(&[
        when_enters(&become_monarch(you())),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BlockAdditional(Objects::This, 1),
            when: When::AsUsual,
        })
        .only_if(&YOU_ARE_MONARCH),
    ])
    .card()
    .creating(&[&crate::designations::THE_MONARCH]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
