// Generated from the card store by `just card header`: notes go below the end marker.
//! Into the Pit {2}{B}
//! Enchantment
//!
//! You may look at the top card of your library any time.
//! You may cast spells from the top of your library by sacrificing a nonland permanent in addition
//! to paying their other costs.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IntoThePit
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::LOOK_AT_TOP_OF_LIBRARY),
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastFromLibraryTopWithParts {
                spells: Filter::Any,
                parts: &[CostPart::sacrifice(nonland())],
            },
            when: When::AsUsual,
        }),
    ])
    .card();
