// Generated from the card store by `just card header`: notes go below the end marker.
//! Reforge the Soul {3}{R}{R}
//! Sorcery
//!
//! Each player discards their hand, then draws seven cards.
//! Miracle {1}{R} (You may cast this card for its miracle cost when you draw it if it's the first
//! card you drew this turn.)
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReforgeTheSoul
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            discard_cards(hand_of(&each_player())),
            draw(each_player(), 7),
        ])),
        Ability::miracle(),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .casting(&[CastingOption::Miracle(mana("{1}{R}"))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const REFORGE: &str = Card::ReforgeTheSoul;

    pub const SCENARIOS: &[Scenario] = &[
        // Both players discard what they hold, the caster included, and then each draws seven.
        Scenario::new("Reforge the Soul makes each player discard and draw seven")
            .at(1, P0, TurnStep::PrecombatMain)
            .hand(P0, &[REFORGE, Card::Swamp])
            .hand(P1, &[Card::Forest, Card::Forest, Card::Forest])
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .library(P0, &[Card::Island; 8])
            .library(P1, &[Card::Plains; 8])
            .actions(&[
                ME.casts(REFORGE),
                Resolve,
                ME.has_cards(Zone::Hand, 7),
                THEM.has_cards(Zone::Hand, 7),
                ME.has(Zone::Graveyard, Card::Swamp, 1),
                THEM.has(Zone::Graveyard, Card::Forest, 3),
                ME.has(Zone::Graveyard, REFORGE, 1),
            ]),
    ];
}
