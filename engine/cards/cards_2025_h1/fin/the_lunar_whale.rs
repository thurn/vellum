// Generated from the card store by `just card header`: notes go below the end marker.
//! The Lunar Whale {3}{U}
//! Legendary Artifact — Vehicle, 3/5
//!
//! Flying
//! You may look at the top card of your library any time.
//! As long as The Lunar Whale attacked this turn, you may play the top card of your library.
//! Crew 1
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// Whether The Lunar Whale was declared as an attacker this turn, wherever the combat phase
/// stands now.
const ATTACKED: Condition = Condition::Is(Objects::This, Filter::AttackedThisTurn);

pub static CARD: CardDef = Printed::TheLunarWhale
    .keywords(Keywords::FLYING)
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
        })
        .only_if(&ATTACKED),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastFromLibraryTop {
                spells: Filter::Any,
                pay_life: false,
            },
            when: When::AsUsual,
        })
        .only_if(&ATTACKED)
        .in_paragraph_before(),
        Ability::crew(1),
    ])
    .card();
