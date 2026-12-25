// Generated from the card store by `just card header`: notes go below the end marker.
//! Sigarda, Font of Blessings {2}{G}{W}
//! Legendary Creature — Angel, 4/4
//!
//! Flying
//! Other permanents you control have hexproof.
//! You may look at the top card of your library any time.
//! You may cast Angel spells and Human spells from the top of your library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SigardaFontOfBlessings
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::Whose(&Players::You))),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::HEXPROOF)],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::LOOK_AT_TOP_OF_LIBRARY),
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastFromLibraryTop {
                spells: Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Angel),
                    Filter::Subtype(Subtype::Human),
                ]),
                pay_life: false,
            },
            when: When::AsUsual,
        }),
    ])
    .card();
