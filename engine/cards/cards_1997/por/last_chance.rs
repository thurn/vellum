// Generated from the card store by `just card header`: notes go below the end marker.
//! Last Chance {R}{R}
//! Sorcery
//!
//! Take an extra turn after this one. At the beginning of that turn's end step, you lose the game.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LastChance
    .abilities(&[
        Ability::spell().effect(&extra_turn_with_trigger(you(), 1)),
        Ability::triggered(&Trigger::during_extra_turn(TurnStep::End)).effect(&lose_game(you())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CHANCE: &str = Card::LastChance;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Last Chance loses the game in the extra turn's end step, not in this one")
            .hand(P0, &[CHANCE])
            .battlefield(P0, &[Card::Mountain; 2])
            .actions(&[
                ME.casts(CHANCE),
                Resolve,
                advance_to(1, TurnStep::End),
                stack(0),
                advance_to(2, TurnStep::PrecombatMain),
                ME.has_cards(Zone::Hand, 1),
                advance_to(2, TurnStep::End),
                stack(1),
                Resolve,
                wins(THEM),
            ]),
        Scenario::new("An extra turn granted after Last Chance's comes first and loses nothing")
            .interaction(&[Card::TimeWarp])
            .hand(P0, &[CHANCE, Card::TimeWarp])
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .actions(&[
                ME.casts(CHANCE),
                Resolve,
                ME.casts(Card::TimeWarp),
                ME.targets_player(THEM),
                Resolve,
                advance_to(2, TurnStep::End),
                THEM.has_cards(Zone::Hand, 1),
                stack(0),
                advance_to(3, TurnStep::End),
                stack(1),
                Resolve,
                wins(THEM),
            ]),
    ];
}
