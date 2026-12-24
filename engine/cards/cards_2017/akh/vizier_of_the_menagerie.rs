// Generated from the card store by `just card header`: notes go below the end marker.
//! Vizier of the Menagerie {3}{G}
//! Creature — Snake Cleric, 3/4
//!
//! You may look at the top card of your library any time.
//! You may cast creature spells from the top of your library.
//! You can spend mana of any type to cast creature spells.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VizierOfTheMenagerie
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::LOOK_AT_TOP_OF_LIBRARY),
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
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::SpendAnyTypeToCast(creature()),
            when: When::AsUsual,
        }),
    ])
    .card();
