// Generated from the card store by `just card header`: notes go below the end marker.
//! Nykthos Paragon {4}{W}{W}
//! Enchantment Creature — Human Soldier, 4/6
//!
//! Whenever you gain life, you may put that many +1/+1 counters on each creature you control. Do
//! this only once each turn.
// End of the generated card header.
// Provisional (unread 24e797fbdd97, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NykthosParagon
    .abilities(&[Ability::triggered(&Trigger::YOU_GAIN_LIFE)
        .do_only_once_each_turn()
        .effect(&may(
            you(),
            &Effect::AddCounters {
                objects: permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                kind: CounterKind::PlusOne,
                count: Amount::Carried,
            },
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Nykthos Paragon puts counters for only the first life gain of a turn")
                .interaction(&[Card::WhitesunsPassage])
                .battlefield(
                    P0,
                    &[
                        Card::NykthosParagon,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                    ],
                )
                .hand(P0, &[Card::WhitesunsPassage, Card::WhitesunsPassage])
                .actions(&[
                    ME.casts(Card::WhitesunsPassage),
                    Resolve,
                    Resolve,
                    ME.yes(),
                    ME.pt(Card::NykthosParagon, 9, 11),
                    ME.casts(Card::WhitesunsPassage),
                    Resolve,
                    stack(0),
                    ME.pt(Card::NykthosParagon, 9, 11),
                ]),
        ];
}
