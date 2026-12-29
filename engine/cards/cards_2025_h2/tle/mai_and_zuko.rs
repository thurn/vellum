// Generated from the card store by `just card header`: notes go below the end marker.
//! Mai and Zuko {1}{U}{B}{R}
//! Legendary Creature — Human Noble Ally, 3/5
//!
//! Firebending 3
//! You may cast Ally spells and artifact spells as though they had flash.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MaiAndZuko
    .abilities(&[
        firebending(3),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastSpells(Filter::AnyOf(&[
                Filter::Subtype(Subtype::Ally),
                Filter::Types(Types::ARTIFACT),
            ])),
            when: When::AsInstant,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
