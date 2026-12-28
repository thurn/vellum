// Generated from the card store by `just card header`: notes go below the end marker.
//! Thundermane Dragon {3}{R}
//! Creature — Dragon, 4/4
//!
//! Flying
//! You may look at the top card of your library any time.
//! You may cast creature spells with power 4 or greater from the top of your library. If you cast a
//! creature spell this way, it gains haste until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThundermaneDragon
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::LOOK_AT_TOP_OF_LIBRARY),
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastFromLibraryTopWithHaste(Filter::All(&[
                creature(),
                power_at_least(4),
            ])),
            when: When::AsUsual,
        }),
    ])
    .card();
