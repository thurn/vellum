// Generated from the card store by `just card header`: notes go below the end marker.
//! Korlessa, Scale Singer {G}{U}
//! Legendary Creature — Dragon Bard, 1/4
//!
//! You may look at the top card of your library any time.
//! You may cast Dragon spells from the top of your library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KorlessaScaleSinger
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::LOOK_AT_TOP_OF_LIBRARY),
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastFromLibraryTop {
                spells: Filter::Subtype(Subtype::Dragon),
                pay_life: false,
            },
            when: When::AsUsual,
        }),
    ])
    .card();
