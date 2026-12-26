// Generated from the card store by `just card header`: notes go below the end marker.
//! Tasha's Hideous Laughter {1}{U}{U}
//! Sorcery
//!
//! Each opponent exiles cards from the top of their library until that player has exiled cards with
//! total mana value 20 or greater.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TashasHideousLaughter
    .abilities(&[Ability::spell().effect(&for_each_player(
        each_opponent(),
        &Effect::ExileUntil {
            player: Players::ThatPlayer,
            matching: ExileMatch::TotalManaValue(20),
            when_found: &Effect::Sequence(&[]),
        },
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const LAUGHTER: &str = Card::TashasHideousLaughter;
    const LANDS: &[&str] = &[Card::Island, Card::Island, Card::Island];
    // Its mana value is 11.
    const ELEVEN: &str = Card::DarksteelColossus;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("lands add nothing, and the card that reaches 20 is the last")
            .interaction(&[ELEVEN])
            .battlefield(P0, LANDS)
            .hand(P0, &[LAUGHTER])
            .library(P0, &[Card::Island; 3])
            .library(
                P1,
                &[
                    ELEVEN,
                    Card::Forest,
                    ELEVEN,
                    Card::Forest,
                    Card::Forest,
                    ELEVEN,
                    Card::Swamp,
                ],
            )
            .actions(&[
                ME.casts(LAUGHTER),
                Resolve,
                THEM.has(Zone::Exile, ELEVEN, 2),
                THEM.has(Zone::Exile, Card::Forest, 1),
                THEM.has(Zone::Library, ELEVEN, 1),
                THEM.has(Zone::Library, Card::Swamp, 1),
                ME.has_cards(Zone::Library, 3),
            ]),
        Scenario::new("a library with too little mana value is exiled whole")
            .interaction(&[ELEVEN])
            .battlefield(P0, LANDS)
            .hand(P0, &[LAUGHTER])
            .library(P1, &[Card::Forest, ELEVEN, Card::Forest])
            .actions(&[
                ME.casts(LAUGHTER),
                Resolve,
                THEM.has_cards(Zone::Library, 0),
                THEM.has_cards(Zone::Exile, 3),
            ]),
    ];
}
