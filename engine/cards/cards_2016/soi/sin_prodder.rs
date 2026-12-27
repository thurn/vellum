// Generated from the card store by `just card header`: notes go below the end marker.
//! Sin Prodder {2}{R}
//! Creature — Devil, 3/2
//!
//! Menace
//! At the beginning of your upkeep, reveal the top card of your library. Any opponent may have you
//! put that card into your graveyard. If a player does, this creature deals damage to that player
//! equal to that card's mana value. Otherwise, put that card into your hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SinProdder
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, you())).effect(&sequence(&[
            reveal(top_of_library(&you(), 1)),
            Effect::FirstWilling(
                Players::EachOpponent,
                &sequence(&[
                    put_into_graveyard(those()),
                    Effect::DealDamage {
                        to: Recipients::Players(Players::ThatPlayer),
                        amount: Amount::ManaValue(those()),
                    },
                ]),
                &return_to_hand(those()),
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PRODDER: &str = Card::SinProdder;
    const THIRD: Player = Player(P2);

    /// Three seats, from P2's end step to P0's upkeep, with a mana value 3 card on top.
    const fn pod(name: &'static str) -> Scenario {
        Scenario::new(name)
            .seats(3)
            .at(3, P2, TurnStep::End)
            .battlefield(P0, &[PRODDER])
            .library(P0, &[PRODDER, Card::Mountain])
    }

    pub const SCENARIOS: &[Scenario] = &[
        pod("Sin Prodder's card goes to the graveyard when the second opponent accepts").actions(
            &[
                advance_to(4, TurnStep::Upkeep),
                Resolve,
                THEM.no(),
                THIRD.yes(),
                THEM.life(20),
                THIRD.life(17),
                ME.has(Zone::Graveyard, PRODDER, 1),
            ],
        ),
        pod("Sin Prodder's card goes to hand when every opponent declines").actions(&[
            advance_to(4, TurnStep::Upkeep),
            Resolve,
            THEM.no(),
            THIRD.no(),
            THEM.life(20),
            THIRD.life(20),
            ME.has(Zone::Hand, PRODDER, 1),
            ME.has(Zone::Graveyard, PRODDER, 0),
        ]),
    ];
}
