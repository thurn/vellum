// Generated from the card store by `just card header`: notes go below the end marker.
//! One with the Multiverse {6}{U}{U}
//! Enchantment
//!
//! You may look at the top card of your library any time.
//! You may play lands and cast spells from the top of your library.
//! Once during each of your turns, you may cast a spell from your hand or the top of your library
//! without paying its mana cost.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Your hand or the top of your library".
const HAND_OR_LIBRARY: ZoneSet = ZoneSet::HAND.union(ZoneSet::LIBRARY);

pub static CARD: CardDef = Printed::OneWithTheMultiverse
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::LOOK_AT_TOP_OF_LIBRARY),
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::PlayLandsFrom(Zone::Library),
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastFromLibraryTop {
                spells: Filter::Any,
                pay_life: false,
            },
            when: When::AsUsual,
        })
        .in_paragraph_before(),
        Ability::rule_change(&RuleChange::cast_free_once_each_turn(
            Filter::Any,
            HAND_OR_LIBRARY,
        )),
    ])
    .card();
