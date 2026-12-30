// Generated from the card store by `just card header`: notes go below the end marker.
//! Lathiel, the Bounteous Dawn {2}{G}{W}
//! Legendary Creature — Unicorn, 2/2
//!
//! Lifelink
//! At the beginning of each end step, if you gained life this turn, distribute up to that many
//! +1/+1 counters among any number of other target creatures.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{DividedTotal, SpecIx};

const LIFE_GAINED: Amount = Amount::Tally(Players::You, Tally::LifeGained, Span::ThisTurn);

pub static CARD: CardDef = Printed::LathielTheBounteousDawn
    .keywords(Keywords::LIFELINK)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .only_if(&Condition::GainedLifeThisTurn(Players::You))
            .target(&TargetSpec::permanent(creature()).other().range(0, u8::MAX))
            .effect(&Effect::AddCounters {
                objects: Objects::Target(SpecIx::new(0)),
                kind: CounterKind::PlusOne,
                count: Amount::Divided {
                    spec: SpecIx::new(0),
                    total: DividedTotal::UpTo(&LIFE_GAINED),
                },
            }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const LATHIEL: &str = Card::LathielTheBounteousDawn;
    const BASE: Scenario = Scenario::new("")
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[LATHIEL, Prop::Vanilla, Prop::GreenCreature]);

    pub const SCENARIOS: &[Scenario] = &[
        BASE.titled("Lathiel distributes fewer counters than the life gained")
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(LATHIEL),
                ME.done_attacking(),
                advance_to(1, TurnStep::PostcombatMain),
                ME.passes(),
                ME.target_count(1),
                ME.targets(Prop::Vanilla),
                ME.chooses_number(1),
                Resolve,
                ME.counters(Prop::Vanilla, CounterKind::PlusOne, 1),
                ME.counters(Prop::GreenCreature, CounterKind::PlusOne, 0),
            ]),
        Scenario::new("Lathiel splits a chosen total between two creatures")
            .at(1, P0, TurnStep::PrecombatMain)
            .permanents(
                P0,
                &[
                    Permanent::new(LATHIEL).counters(CounterKind::PlusOne, 1),
                    Permanent::new(Prop::Vanilla),
                    Permanent::new(Prop::GreenCreature),
                ],
            )
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(LATHIEL),
                ME.done_attacking(),
                advance_to(1, TurnStep::PostcombatMain),
                ME.passes(),
                ME.target_count(2),
                ME.targets(Prop::Vanilla),
                ME.chooses_number(3),
                ME.answers(DecisionKind::ChooseObject, Pick::Number { n: 2 }),
                Resolve,
                ME.counters(Prop::Vanilla, CounterKind::PlusOne, 2),
                ME.counters(Prop::GreenCreature, CounterKind::PlusOne, 1),
            ]),
        BASE.titled("Lathiel may distribute no counters").actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(LATHIEL),
            ME.done_attacking(),
            advance_to(1, TurnStep::PostcombatMain),
            ME.passes(),
            ME.target_count(0),
            Resolve,
            ME.counters(Prop::Vanilla, CounterKind::PlusOne, 0),
        ]),
    ];
}
