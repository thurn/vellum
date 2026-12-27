// Generated from the card store by `just card header`: notes go below the end marker.
//! Skirk Shaman {1}{R}{R}
//! Creature — Goblin Shaman, 2/2
//!
//! This creature can't be blocked except by artifact creatures and/or red creatures.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkirkShaman
    .abilities(&[Ability::rule_change(&blocked_by(
        Objects::This,
        BlockedBy::OnlyMatching(&Filter::AnyOf(&[
            Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
            ]),
            Filter::All(&[Filter::Colors(Colors::RED), Filter::Types(Types::CREATURE)]),
        ])),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
