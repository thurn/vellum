// Generated from the card store by `just card header`: notes go below the end marker.
//! Gul Dukat, Colonial Prefect {4}{B}{B}{B}
//! Legendary Creature — Cardassian Rogue, 6/6
//!
//! Menace
//! At the beginning of each end step, each opponent loses life equal to the life that player lost
//! this turn. You gain life equal to the life lost this way. (Damage causes loss of life.)
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GulDukatColonialPrefect
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer)).effect(&sequence(
            &[
                for_each_player(
                    each_opponent(),
                    &Effect::LoseLife {
                        player: that_player(),
                        amount: Amount::Tally(Players::ThatPlayer, Tally::LifeLost, Span::ThisTurn),
                    },
                ),
                Effect::GainLife {
                    player: you(),
                    amount: Amount::ThatMany,
                },
            ],
        )),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Gul Dukat doubles each opponent's own loss and gains the total")
                .seats(3)
                .interaction(&[Card::LavaSpike, Card::Shock])
                .battlefield(
                    P0,
                    &[
                        Card::GulDukatColonialPrefect,
                        Card::Mountain,
                        Card::Mountain,
                    ],
                )
                .hand(P0, &[Card::LavaSpike, Card::Shock])
                .actions(&[
                    ME.casts(Card::LavaSpike),
                    ME.targets_player(Player(P1)),
                    Resolve,
                    ME.casts(Card::Shock),
                    ME.targets_player(Player(P2)),
                    Resolve,
                    ME.passes(),
                    ME.done_attacking(),
                    advance_to(1, TurnStep::End),
                    Resolve,
                    THEM.life(14),
                    Player(P2).life(16),
                    ME.life(25),
                ]),
        ];
}
