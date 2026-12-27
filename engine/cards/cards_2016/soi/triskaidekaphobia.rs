// Generated from the card store by `just card header`: notes go below the end marker.
//! Triskaidekaphobia {3}{B}
//! Enchantment
//!
//! At the beginning of your upkeep, choose one —
//! • Each player with exactly 13 life loses the game, then each player gains 1 life.
//! • Each player with exactly 13 life loses the game, then each player loses 1 life.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const AT_13_LIFE: Players = Players::Who(
    &Players::EachPlayer,
    &Condition::Compare(
        Amount::Life(Players::You),
        Comparison::Equal,
        Amount::Fixed(13),
    ),
);

pub static CARD: CardDef = Printed::Triskaidekaphobia
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, you())).choosing(&Modal::choose_one(
            &[
                Mode::new(
                    &sequence(&[lose_game(AT_13_LIFE), gain_life(Players::EachPlayer, 1)]),
                    &[],
                ),
                Mode::new(
                    &sequence(&[lose_game(AT_13_LIFE), lose_life(Players::EachPlayer, 1)]),
                    &[],
                ),
            ],
        )),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Then, Join::Then])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PHOBIA: &str = Card::Triskaidekaphobia;
    const THIRD: Player = Player(P2);

    /// Three seats, from P2's end step to P0's upkeep, with P1 at exactly 13 life.
    const fn pod(name: &'static str, third: i16) -> Scenario {
        Scenario::new(name)
            .seats(3)
            .at(3, P2, TurnStep::End)
            .battlefield(P0, &[PHOBIA])
            .battlefield(P1, &[Card::Island])
            .life(P1, 13)
            .life(P2, third)
    }

    pub const SCENARIOS: &[Scenario] = &[
        pod(
            "Triskaidekaphobia removes the player at 13, then each player gains 1",
            12,
        )
        .actions(&[
            ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
            Resolve,
            THEM.controls(Card::Island, 0),
            ME.life(21),
            THIRD.life(13),
        ]),
        pod(
            "Triskaidekaphobia removes the player at 13, then each player loses 1",
            14,
        )
        .actions(&[
            ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
            Resolve,
            THEM.controls(Card::Island, 0),
            ME.life(19),
            THIRD.life(13),
        ]),
    ];
}
