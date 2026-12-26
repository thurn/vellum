// Generated from the card store by `just card header`: notes go below the end marker.
//! Precognition Field {3}{U}
//! Enchantment
//!
//! You may look at the top card of your library any time.
//! You may cast instant and sorcery spells from the top of your library.
//! {3}: Exile the top card of your library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PrecognitionField
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::LOOK_AT_TOP_OF_LIBRARY),
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastFromLibraryTop {
                spells: instant_or_sorcery(),
                pay_life: false,
            },
            when: When::AsUsual,
        }),
        Ability::activated(Cost::mana(mana("{3}"))).effect(&exile(top_of_library(&you(), 1))),
    ])
    .card();
