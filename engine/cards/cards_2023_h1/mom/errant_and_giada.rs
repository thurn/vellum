// Generated from the card store by `just card header`: notes go below the end marker.
//! Errant and Giada {1}{W}{U}
//! Legendary Creature — Human Angel, 2/3
//!
//! Flash
//! Flying
//! You may look at the top card of your library any time.
//! You may cast spells with flash or flying from the top of your library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ErrantAndGiada
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::LOOK_AT_TOP_OF_LIBRARY),
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastFromLibraryTop {
                spells: Filter::AnyOf(&[
                    Filter::Keywords(Keywords::FLASH),
                    Filter::Keywords(Keywords::FLYING),
                ]),
                pay_life: false,
            },
            when: When::AsUsual,
        }),
    ])
    .card();
