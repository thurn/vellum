// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Game {5}{R}{R}
//! Sorcery
//!
//! Each player hides at least one item, then all players reveal them simultaneously. Each player
//! loses life equal to the number of items they revealed. The player who revealed the fewest items
//! then loses half their life, rounded up. If two or more players are tied for fewest, each loses
//! half their life, rounded up.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinGame
    .abilities(&[
        Ability::spell().effect(&Effect::Choice(ChoiceEffect::SecretNumbersKept {
            players: Players::EachPlayer,
            least: 1,
        })),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GAME: &str = Card::GoblinGame;
    const MOUNTAINS: &[&str; 7] = &[Card::Mountain; 7];

    const READY: Scenario = Scenario::new("ready")
        .battlefield(P0, MOUNTAINS)
        .hand(P0, &[GAME]);

    pub const SCENARIOS: &[Scenario] = &[
        READY
            .titled("The player who hid the fewest items loses half of what is left, rounded up")
            .actions(&[
                ME.casts(GAME),
                Resolve,
                // One through the highest life total of a player.
                ME.deciding(DecisionKind::Mode, 20),
                ME.chooses_number(4),
                THEM.chooses_number(1),
                ME.life(16),
                THEM.life(9),
            ]),
        READY
            .titled("Players tied for the fewest items each lose half their life, rounded up")
            .actions(&[
                ME.casts(GAME),
                Resolve,
                ME.chooses_number(3),
                THEM.chooses_number(3),
                ME.life(8),
                THEM.life(8),
            ]),
        READY
            .titled("A player may hide more items than their life total and loses all of it")
            .life(P1, 5)
            .actions(&[
                ME.casts(GAME),
                Resolve,
                ME.chooses_number(2),
                THEM.chooses_number(8),
                ME.life(9),
                THEM.life(-3),
                wins(ME),
            ]),
        READY
            .titled("Half of a negative life total is nothing")
            .life(P0, 3)
            .actions(&[
                ME.casts(GAME),
                Resolve,
                ME.chooses_number(10),
                THEM.chooses_number(10),
                ME.life(-7),
                THEM.life(5),
                wins(THEM),
            ]),
        Scenario::new("Among three players only those with the fewest items lose half")
            .seats(3)
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P1, MOUNTAINS)
            .hand(P1, &[GAME])
            .library(P0, &[Card::Mountain; 4])
            .library(P1, &[Card::Mountain; 4])
            .library(P2, &[Card::Mountain; 4])
            .actions(&[
                Player(P1).casts(GAME),
                Resolve,
                // Turn order from the active player.
                Player(P1).chooses_number(5),
                Player(P2).chooses_number(2),
                Player(P0).chooses_number(2),
                Player(P1).life(15),
                Player(P2).life(9),
                Player(P0).life(9),
            ]),
    ];
}
