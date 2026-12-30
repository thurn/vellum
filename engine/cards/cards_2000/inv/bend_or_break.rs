// Generated from the card store by `just card header`: notes go below the end marker.
//! Bend or Break {3}{R}
//! Sorcery
//!
//! Each player separates all nontoken lands they control into two piles. For each player, one of
//! their piles is chosen by one of their opponents of their choice. Destroy all lands in the chosen
//! piles. Tap all lands in the other piles.
// End of the generated card header.
// Provisional (no-oracle, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BendOrBreak
    .abilities(&[Ability::spell().effect(&Effect::Choice(
        ChoiceEffect::SeparateEachChosenByOpponent {
            among: Filter::All(&[land(), nontoken()]),
        },
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Bend or Break destroys the chosen piles and taps the others")
                .battlefield(
                    P0,
                    &[
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                    ],
                )
                .battlefield(P1, &[Card::Island, Card::Forest])
                // A land still to play keeps the turn here after the spell resolves.
                .hand(P0, &[Card::BendOrBreak, Card::Mountain])
                .actions(&[
                    ME.casts(Card::BendOrBreak),
                    Resolve,
                    ME.picks_up_to(Card::Mountain),
                    ME.done_picking(),
                    THEM.picks_up_to(Card::Island),
                    THEM.done_picking(),
                    THEM.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
                    ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
                    ME.controls(Card::Mountain, 3),
                    THEM.controls(Card::Forest, 0),
                    THEM.controls(Card::Island, 1),
                    ME.tapped(Card::Mountain, 3),
                    THEM.tapped(Card::Island, 1),
                ]),
        ];
}
