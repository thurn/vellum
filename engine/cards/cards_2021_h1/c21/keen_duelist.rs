// Generated from the card store by `just card header`: notes go below the end marker.
//! Keen Duelist {1}{B}
//! Creature — Human Wizard, 2/2
//!
//! At the beginning of your upkeep, you and target opponent each reveal the top card of your
//! library. You each lose life equal to the mana value of the card revealed by the other player.
//! You each put the card you revealed into your hand.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "You and target opponent".
const THEY: Players = you_and_target_player();

pub static CARD: CardDef = Printed::KeenDuelist
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                Effect::Reveal(top_of_library(&THEY, 1)),
                for_each_player(
                    THEY,
                    &Effect::LoseLife {
                        player: that_player(),
                        amount: Amount::ManaValue(Objects::RevealedBy(&each_player_other_than(
                            &that_player(),
                        ))),
                    },
                ),
                Effect::ReturnToHand(Objects::RevealedBy(&THEY)),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DUELIST: &str = Card::KeenDuelist;
    const BEARS: &str = Card::GrizzlyBears;
    const ANGEL: &str = Card::SerraAngel;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "each player loses life equal to the other's revealed mana value and takes their card",
        )
        .interaction(&[ANGEL])
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(P0, &[DUELIST])
        .library(P0, &[BEARS, Card::Forest])
        // P1 draws the Swamp on turn 2, leaving Serra Angel on top for turn 3's upkeep.
        .library(P1, &[Card::Swamp, ANGEL, Card::Plains])
        .actions(&[
            advance_to(3, TurnStep::Upkeep),
            Resolve,
            ME.life(15),
            THEM.life(18),
            ME.has(Zone::Hand, BEARS, 1),
            THEM.has(Zone::Hand, ANGEL, 1),
        ]),
        Scenario::new("an untargeted opponent in a three-player game is unaffected")
            .seats(3)
            .interaction(&[ANGEL])
            .at(3, P2, TurnStep::End)
            .battlefield(P0, &[DUELIST])
            .library(P0, &[BEARS, Card::Forest])
            .library(P1, &[Card::Island, Card::Island])
            .library(P2, &[ANGEL, Card::Plains])
            .actions(&[
                ME.targets_player(Player(P2)),
                Resolve,
                ME.life(15),
                Player(P2).life(18),
                Player(P1).life(20),
                ME.has(Zone::Hand, BEARS, 1),
                Player(P2).has(Zone::Hand, ANGEL, 1),
                Player(P1).has(Zone::Hand, Card::Island, 0),
                Player(P1).has_cards(Zone::Hand, 0),
            ]),
    ];
}
