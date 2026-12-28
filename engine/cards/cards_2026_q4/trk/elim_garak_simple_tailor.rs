// Generated from the card store by `just card header`: notes go below the end marker.
//! Elim Garak, Simple Tailor {2}{B}
//! Legendary Creature — Cardassian Rogue, 3/3
//!
//! Menace
//! Whenever you face a dilemma, each opponent loses 2 life and you gain 2 life. (You face a dilemma
//! as you choose one or more modes for a spell or ability.)
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElimGarakSimpleTailor
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(&const { Trigger::faces_dilemma(Players::You) }).effect(&sequence(&[
            lose_life(each_opponent(), 2),
            gain_life(you(), 2),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Elim Garak drains for two when its controller faces a dilemma")
                .interaction(&[Card::Slagstorm])
                .battlefield(
                    P0,
                    &[
                        Card::ElimGarakSimpleTailor,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                    ],
                )
                .hand(P0, &[Card::Slagstorm])
                .actions(&[
                    ME.casts(Card::Slagstorm),
                    // The second mode printed: damage to each player.
                    ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
                    Resolve,
                    ME.life(22),
                    THEM.life(18),
                ]),
        ];
}
