// Generated from the card store by `just card header`: notes go below the end marker.
//! Auntie Blyte, Bad Influence {2}{R}
//! Legendary Creature — Devil Advisor, 2/2
//!
//! Flying
//! Whenever a source you control deals damage to you, put that many +1/+1 counters on Auntie Blyte.
//! {1}{R}, {T}, Remove X +1/+1 counters from Auntie Blyte: It deals X damage to any target.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{SpecIx, Subject};

pub static CARD: CardDef = Printed::AuntieBlyteBadInfluence
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::deals_damage_to(
            Subject::A(Filter::Whose(&Players::You)),
            Players::You,
            false,
        ))
        .effect(&Effect::AddCounters {
            objects: this(),
            kind: CounterKind::PlusOne,
            count: Amount::Carried,
        }),
        Ability::activated(Cost::of(
            mana("{1}{R}"),
            &[CostPart::TAP, CostPart::remove_x(CounterKind::PlusOne)],
        ))
        .target(&TargetSpec::any_target())
        .effect(&Effect::DealDamage {
            to: Recipients::target(SpecIx::new(0)),
            amount: Amount::X,
        }),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const AUNTIE: &str = Card::AuntieBlyteBadInfluence;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Your own spell is a source you control")
            .interaction(&[Card::LightningBolt])
            .battlefield(P0, &[AUNTIE, Card::Mountain])
            .hand(P0, &[Card::LightningBolt])
            .actions(&[
                ME.casts(Card::LightningBolt),
                ME.targets_player(ME),
                Resolve,
                Resolve,
                ME.life(17),
                ME.counters(AUNTIE, CounterKind::PlusOne, 3),
            ]),
        Scenario::new("Prevented damage puts no counters")
            .interaction(&[Card::LightningBolt, Card::HealingSalve])
            .battlefield(P0, &[AUNTIE, Card::Mountain, Card::Plains])
            .hand(P0, &[Card::LightningBolt, Card::HealingSalve])
            .actions(&[
                ME.casts(Card::HealingSalve),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
                ME.targets_player(ME),
                Resolve,
                ME.casts(Card::LightningBolt),
                ME.targets_player(ME),
                Resolve,
                ME.life(20),
                stack(0),
                ME.counters(AUNTIE, CounterKind::PlusOne, 0),
            ]),
        Scenario::new("An opponent's source puts no counters")
            .interaction(&[Card::LightningBolt])
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[AUNTIE])
            .battlefield(P1, &[Card::Mountain])
            .hand(P1, &[Card::LightningBolt])
            .actions(&[
                THEM.casts(Card::LightningBolt),
                THEM.targets_player(ME),
                Resolve,
                ME.life(17),
                stack(0),
                ME.counters(AUNTIE, CounterKind::PlusOne, 0),
            ]),
    ];
}
