// Generated from the card store by `just card header`: notes go below the end marker.
//! Phyrexian Censor {2}{W}
//! Creature — Phyrexian Wizard, 3/3
//!
//! Each player can't cast more than one non-Phyrexian spell each turn.
//! Non-Phyrexian creatures enter tapped.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhyrexianCensor
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::SpellCap {
                spells: Filter::Not(&Filter::Subtype(Subtype::Phyrexian)),
                limit: 1,
            },
            when: When::Never,
        }),
        Ability::replacing(&Replacement::enter_tapped(&Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Subtype(Subtype::Phyrexian)),
        ]))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
