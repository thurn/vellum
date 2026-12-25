// Generated from the card store by `just card header`: notes go below the end marker.
//! Johann, Apprentice Sorcerer {2}{U}{R}
//! Legendary Creature — Human Wizard Sorcerer, 2/5
//!
//! You may look at the top card of your library any time.
//! Once each turn, you may cast an instant or sorcery spell from the top of your library. (You
//! still pay its costs. Timing rules still apply.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JohannApprenticeSorcerer
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::LOOK_AT_TOP_OF_LIBRARY),
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastFromLibraryTopOnceEachTurn {
                spells: instant_or_sorcery(),
            },
            when: When::AsUsual,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
