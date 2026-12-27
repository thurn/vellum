// Generated from the card store by `just card header`: notes go below the end marker.
//! Garruk's Horde {5}{G}{G}
//! Creature — Beast, 7/7
//!
//! Trample
//! Play with the top card of your library revealed.
//! You may cast creature spells from the top of your library. (Do this only any time you could cast
//! that creature spell. You still pay the spell's costs.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GarruksHorde
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::TOP_CARD_REVEALED),
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastFromLibraryTop {
                spells: creature(),
                pay_life: false,
            },
            when: When::AsUsual,
        }),
    ])
    .card();
