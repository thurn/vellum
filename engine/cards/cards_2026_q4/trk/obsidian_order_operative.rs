// Generated from the card store by `just card header`: notes go below the end marker.
//! Obsidian Order Operative {3}{B}
//! Creature — Cardassian Officer Spy, 2/5
//!
//! Whenever you face a dilemma, each opponent loses 1 life and you gain 1 life. (You face a dilemma
//! as you choose one or more modes for a spell or ability.)
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ObsidianOrderOperative
    .abilities(&[
        Ability::triggered(&const { Trigger::faces_dilemma(Players::You) }).effect(&sequence(&[
            lose_life(each_opponent(), 1),
            gain_life(you(), 1),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("The Operative drains for one when its controller faces a dilemma")
                .interaction(&[Card::Slagstorm])
                .battlefield(
                    P0,
                    &[
                        Card::ObsidianOrderOperative,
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
                    ME.life(21),
                    THEM.life(19),
                ]),
        ];
}
