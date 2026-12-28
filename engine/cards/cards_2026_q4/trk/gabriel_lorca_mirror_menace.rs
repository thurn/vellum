// Generated from the card store by `just card header`: notes go below the end marker.
//! Gabriel Lorca, Mirror Menace {4}{B}
//! Legendary Creature — Human Rogue Officer, 5/4
//!
//! Menace
//! Whenever you face a dilemma, you may pay {B}. If you do, return this card from your graveyard to
//! your hand. (You face a dilemma as you choose one or more modes for a spell or ability.)
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GabrielLorcaMirrorMenace
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(&const { Trigger::faces_dilemma(Players::You) })
            .in_graveyard()
            .effect(&sequence(&[
                may_pay(you(), mana("{B}")),
                if_then(if_you_do(), &return_to_hand(this())),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Gabriel Lorca is paid back from the graveyard on a dilemma")
                .interaction(&[Card::Slagstorm])
                .graveyard(P0, &[Card::GabrielLorcaMirrorMenace])
                .battlefield(
                    P0,
                    &[Card::Mountain, Card::Mountain, Card::Mountain, Card::Swamp],
                )
                .hand(P0, &[Card::Slagstorm])
                .actions(&[
                    ME.casts(Card::Slagstorm),
                    // The second mode printed: damage to each player.
                    ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
                    Resolve,
                    ME.yes(),
                    ME.has(Zone::Hand, Card::GabrielLorcaMirrorMenace, 1),
                ]),
        ];
}
