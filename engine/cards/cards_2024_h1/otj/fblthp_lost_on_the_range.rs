// Generated from the card store by `just card header`: notes go below the end marker.
//! Fblthp, Lost on the Range {1}{U}{U}
//! Legendary Creature — Homunculus, 1/1
//!
//! Ward {2}
//! You may look at the top card of your library any time.
//! The top card of your library has plot. The plot cost is equal to its mana cost.
//! You may plot nonland cards from the top of your library.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FblthpLostOnTheRange
    .abilities(&[
        Ability::ward(Cost::mana(mana("{2}"))),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::LOOK_AT_TOP_OF_LIBRARY),
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::PlotFromLibraryTop,
            when: When::AsUsual,
        }),
    ])
    .card();
