// Generated from the card store by `just card header`: notes go below the end marker.
//! Petrified Wood-Kin {6}{G}
//! Creature — Elemental Warrior, 3/3
//!
//! This spell can't be countered.
//! Bloodthirst X (This creature enters with X +1/+1 counters on it, where X is the damage dealt to
//! your opponents this turn.)
//! Protection from instants
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PetrifiedWoodKin
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Counter(Objects::This),
            when: When::Never,
        }),
        Ability::bloodthirst_x(),
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::From(
                &Filter::Types(Types::INSTANT),
            ))],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
