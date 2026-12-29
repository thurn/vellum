// Generated from the card store by `just card header`: notes go below the end marker.
//! Chong and Lily, Nomads {3}{R}
//! Legendary Creature — Human Bard Ally, 3/3
//!
//! Whenever one or more Bards you control attack, choose one —
//! • Put a lore counter on each of any number of target Sagas you control.
//! • Creatures you control get +1/+0 until end of turn for each lore counter among Sagas you
//! control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static TRIGGER_0: Trigger = Trigger::attack_with(
    Players::You,
    Filter::Subtype(Subtype::Bard),
    Declared::at_least(1),
);

static YOUR_SAGAS: Objects = permanents(Filter::All(&[
    Filter::Subtype(Subtype::Saga),
    Filter::Whose(&Players::You),
]));

static LORE_COUNTERS: Amount = Amount::Counters(YOUR_SAGAS, CounterKind::Lore);

static MODAL: Modal = Modal::choose_one(&[
    Mode::new(
        &Effect::AddCounters {
            objects: target(),
            kind: CounterKind::Lore,
            count: Amount::Fixed(1),
        },
        &[TargetSpec::up_to(
            u8::MAX,
            TargetKind::Permanent,
            Filter::All(&[Filter::Subtype(Subtype::Saga), Filter::Whose(&Players::You)]),
        )],
    ),
    Mode::new(
        &modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::plus_pt_by(&LORE_COUNTERS, &Amount::Fixed(0))],
            Duration::EndOfTurn,
        ),
        &[],
    ),
]);

pub static CARD: CardDef = Printed::ChongAndLilyNomads
    .abilities(&[Ability::triggered(&TRIGGER_0).choosing(&MODAL)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CHONG: &str = Card::ChongAndLilyNomads;
    const SAGA: &str = Card::HistoryOfBenalia;

    const fn mode(n: u64) -> Action {
        ME.answers(DecisionKind::Mode, Pick::Number { n })
    }

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Mode one puts a lore counter on a Saga and triggers its chapter")
            .interaction(&[SAGA])
            .battlefield(P0, &[CHONG])
            .permanents(P0, &[Permanent::new(SAGA).counters(CounterKind::Lore, 1)])
            .library(P0, &[Card::Mountain; 3])
            .library(P1, &[Card::Mountain; 3])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(CHONG),
                mode(0),
                ME.target_count(1),
                Resolve,
                // The second chapter ability of History of Benalia triggers immediately.
                stack(1),
                Resolve,
                ME.counters(SAGA, CounterKind::Lore, 2),
                ME.controls("Knight Token", 1),
            ]),
        Scenario::new("Mode two gives creatures +1/+0 for each lore counter among Sagas")
            .interaction(&[SAGA])
            .battlefield(P0, &[CHONG, Prop::Vanilla])
            .permanents(P0, &[Permanent::new(SAGA).counters(CounterKind::Lore, 2)])
            .library(P0, &[Card::Mountain; 3])
            .library(P1, &[Card::Mountain; 3])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(CHONG),
                ME.done_attacking(),
                mode(1),
                Resolve,
                ME.pt(CHONG, 5, 3),
                ME.pt(Prop::Vanilla, 4, 1),
            ]),
    ];
}
