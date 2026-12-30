// Generated from the card store by `just card header`: notes go below the end marker.
//! Elsha of the Infinite {2}{U}{R}{W}
//! Legendary Creature — Djinn Monk, 3/3
//!
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
//! You may look at the top card of your library any time.
//! You may cast noncreature spells from the top of your library. If you cast a spell this way, you
//! may cast it as though it had flash.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElshaOfTheInfinite
    .abilities(&[
        Ability::prowess(),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::LOOK_AT_TOP_OF_LIBRARY),
            when: When::AsUsual,
        }),
        // "If you cast a spell this way, you may cast it as though it had flash."
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastFromLibraryTop {
                spells: noncreature(),
                pay_life: false,
            },
            when: When::AsInstant,
        }),
    ])
    .card();
