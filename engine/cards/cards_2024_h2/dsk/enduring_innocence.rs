// Generated from the card store by `just card header`: notes go below the end marker.
//! Enduring Innocence {1}{W}{W}
//! Enchantment Creature — Sheep Glimmer, 2/1
//!
//! Lifelink
//! Whenever one or more other creatures you control with power 2 or less enter, draw a card. This
//! ability triggers only once each turn.
//! When Enduring Innocence dies, if it was a creature, return it to the battlefield under its
//! owner's control. It's an enchantment. (It's not a creature.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        power_at_most(2),
    ])),
)
.batched();

pub static CARD: CardDef = Printed::EnduringInnocence
    .keywords(Keywords::LIFELINK)
    .abilities(&[
        Ability::triggered(&TRIGGER_0)
            .triggers_once_each_turn()
            .effect(&draw(you(), 1)),
        returns_as_an_enchantment(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Enduring Innocence draws once a turn, and again after it is blinked")
                .interaction(&[Card::LlanowarElves, Card::MomentaryBlink])
                .battlefield(
                    P0,
                    &[
                        Card::EnduringInnocence,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Plains,
                    ],
                )
                .hand(
                    P0,
                    &[
                        Card::LlanowarElves,
                        Card::LlanowarElves,
                        Card::LlanowarElves,
                        Card::MomentaryBlink,
                    ],
                )
                .library(P0, &[Card::Island; 6])
                .library(P1, &[Card::Island; 6])
                .actions(&[
                    ME.casts(Card::LlanowarElves),
                    Resolve,
                    Resolve,
                    ME.has_cards(Zone::Hand, 4),
                    ME.casts(Card::LlanowarElves),
                    Resolve,
                    stack(0),
                    ME.has_cards(Zone::Hand, 3),
                    ME.casts(Card::MomentaryBlink),
                    ME.targets(Card::EnduringInnocence),
                    Resolve,
                    ME.casts(Card::LlanowarElves),
                    Resolve,
                    Resolve,
                    ME.has_cards(Zone::Hand, 2),
                ]),
        ];
}
