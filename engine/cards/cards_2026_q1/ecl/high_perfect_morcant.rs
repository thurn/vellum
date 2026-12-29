// Generated from the card store by `just card header`: notes go below the end marker.
//! High Perfect Morcant {2}{B}{G}
//! Legendary Creature — Elf Noble, 4/4
//!
//! Whenever High Perfect Morcant or another Elf you control enters, each opponent blights 1. (They
//! each put a -1/-1 counter on a creature they control.)
//! Tap three untapped Elves you control: Proliferate. Activate only as a sorcery. (Choose any
//! number of permanents and/or players, then give each another counter of each kind already there.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::HighPerfectMorcant
    .abilities(&[
        Ability::triggered(&Trigger::of(
            TriggerEvent::Enters,
            vellum_card::Subject::ThisOr(Filter::All(&[
                Filter::Subtype(Subtype::Elf),
                Filter::Whose(&Players::You),
            ])),
        ))
        .effect(&Effect::Keyword(&KeywordEffect::Blight {
            player: Players::EachOpponent,
            count: Amount::Fixed(1),
        })),
        Ability::activated(Cost::of_parts(&[CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                filter: Filter::All(&[Filter::Subtype(Subtype::Elf), Filter::Whose(&Players::You)]),
                other: false,
                measure: Measure::Count(3),
            },
        )]))
        .as_a_sorcery()
        .effect(&Effect::Proliferate),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MORCANT: &str = Card::HighPerfectMorcant;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("High Perfect Morcant makes each opponent blight 1 across three seats")
                .seats(3)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(P0, &[Card::Swamp, Card::Swamp, Card::Forest, Card::Forest])
                .hand(P0, &[MORCANT])
                .battlefield(P1, &[Prop::GreenWhiteCreature])
                .battlefield(P2, &[Prop::GreenWhiteCreature])
                .actions(&[
                    ME.casts(MORCANT),
                    Player(P1).counters(Prop::GreenWhiteCreature, CounterKind::MinusOne, 1),
                    Player(P2).counters(Prop::GreenWhiteCreature, CounterKind::MinusOne, 1),
                ]),
        ];
}
