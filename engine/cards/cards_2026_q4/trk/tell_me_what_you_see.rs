// Generated from the card store by `just card header`: notes go below the end marker.
//! Tell Me What You See {1}{B}
//! Enchantment
//!
//! When this enchantment enters, target opponent may have you draw a card. If they don't, they lose
//! 4 life and you surveil 1.
//! Whenever you face a dilemma, you may return this enchantment to its owner's hand. (You face a
//! dilemma as you choose one or more modes for a spell or ability.)
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TellMeWhatYouSee
    .abilities(&[
        when_enters(&sequence(&[
            may(target_player(), &draw(you(), 1)),
            if_then(
                Condition::Not(&Condition::Did),
                &sequence(&[lose_life(target_player(), 4), surveil(you(), 1)]),
            ),
        ]))
        .target(&TargetSpec::opponent()),
        Ability::triggered(&const { Trigger::faces_dilemma(Players::You) })
            .effect(&may(you(), &return_to_hand(this()))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Tell Me What You See returns to hand on a dilemma")
                .interaction(&[Card::Slagstorm])
                .battlefield(
                    P0,
                    &[
                        Card::TellMeWhatYouSee,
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
                    ME.yes(),
                    ME.has(Zone::Hand, Card::TellMeWhatYouSee, 1),
                ]),
        ];
}
