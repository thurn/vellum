// Generated from the card store by `just card header`: notes go below the end marker.
//! Fevered Visions {1}{U}{R}
//! Enchantment
//!
//! At the beginning of each player's end step, that player draws a card. If the player is your
//! opponent and has four or more cards in hand, this enchantment deals 2 damage to that player.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FeveredVisions
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer)).effect(&sequence(
            &[
                draw(that_player(), 1),
                if_then(
                    Condition::All(&[
                        Condition::Not(&Condition::TurnOf(Players::You)),
                        Condition::Compare(
                            Amount::Count(&hand_of(&Players::ThatPlayer)),
                            Comparison::AtLeast,
                            Amount::Fixed(4),
                        ),
                    ]),
                    &deal_damage_to(that_player(), 2),
                ),
            ],
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const VISIONS: &str = Card::FeveredVisions;

    const TABLE: Scenario = Scenario::setup()
        .seats(3)
        .battlefield(P0, &[VISIONS])
        .library(P0, &[Card::Swamp; 3])
        .library(P1, &[Card::Swamp; 3])
        .library(P2, &[Card::Swamp; 3]);

    pub const SCENARIOS: &[Scenario] = &[
        // P1 draws for the turn, then draws the fourth card from the Visions.
        TABLE
            .titled("An opponent with four cards after drawing takes 2 damage")
            .hand(P1, &[Card::Swamp; 2])
            .actions(&[
                advance_to(2, TurnStep::End),
                Resolve,
                THEM.has_cards(Zone::Hand, 4),
                THEM.life(18),
                advance_to(3, TurnStep::End),
                Resolve,
                Player(P2).has_cards(Zone::Hand, 2),
                Player(P2).life(20),
            ]),
        TABLE
            .titled("You draw at your own end step and are never dealt damage")
            .hand(P0, &[Card::Swamp; 4])
            .actions(&[
                advance_to(1, TurnStep::End),
                Resolve,
                ME.has_cards(Zone::Hand, 5),
                ME.life(20),
            ]),
    ];
}
