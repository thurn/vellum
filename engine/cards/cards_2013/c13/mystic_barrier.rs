// Generated from the card store by `just card header`: notes go below the end marker.
//! Mystic Barrier {4}{W}
//! Enchantment
//!
//! When this enchantment enters and at the beginning of your upkeep, choose left or right.
//! Each player may attack only the nearest opponent in the last chosen direction and planeswalkers
//! controlled by that opponent.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SeatDirection;

pub static CARD: CardDef = Printed::MysticBarrier
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS.also(&Trigger::step(TurnStep::Upkeep, Players::You)))
            .effect(&sequence(&[
                choose_value(you(), ChosenKind::Direction),
                Effect::LinkChosen,
            ])),
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::AttackNearest(SeatDirection::Chosen),
            when: When::AsUsual,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BARRIER: &str = Card::MysticBarrier;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "Mystic Barrier asks for a direction as it enters and in each of your upkeeps",
        )
        .battlefield(P0, &[Card::Plains; 5])
        .hand(P0, &[BARRIER])
        .library(P0, &[Card::Plains; 3])
        .library(P1, &[Card::Plains; 3])
        .actions(&[
            ME.casts(BARRIER),
            Resolve,
            stack(1),
            Resolve,
            ME.chooses_named("Left"),
            advance_to(2, TurnStep::End),
            THEM.passes(),
            stack(1),
            Resolve,
            ME.chooses_named("Right"),
            stack(0),
        ]),
        // Ends at the question, so that its picture can be looked at.
        Scenario::new("Mystic Barrier offers left and right")
            .battlefield(P0, &[Card::Plains; 5])
            .hand(P0, &[BARRIER])
            .actions(&[
                ME.casts(BARRIER),
                Resolve,
                Resolve,
                ME.deciding(DecisionKind::ChooseObject, 2),
            ]),
    ];
}
