// Generated from the card store by `just card header`: notes go below the end marker.
//! Assemble the Players {1}{W}
//! Enchantment
//!
//! You may look at the top card of your library any time.
//! Once each turn, you may cast a creature spell with power 2 or less from the top of your library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AssembleThePlayers
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::LOOK_AT_TOP_OF_LIBRARY),
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastFromLibraryTopOnceEachTurn {
                spells: Filter::All(&[creature(), power_at_most(2)]),
            },
            when: When::AsUsual,
        }),
    ])
    .card();
