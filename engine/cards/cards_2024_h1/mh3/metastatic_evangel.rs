// Generated from the card store by `just card header`: notes go below the end marker.
//! Metastatic Evangel {1}{W}
//! Creature — Phyrexian Human Cleric, 3/1
//!
//! Whenever another nontoken creature you control enters, proliferate. (Choose any number of
//! permanents and/or players, then give each another counter of each kind already there.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::MetastaticEvangel
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&Effect::Proliferate)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const EVANGEL: &str = Card::MetastaticEvangel;
    const GROWTH: &str = Card::Battlegrowth;

    // The response adds a second kind of counter before the choice opens. The
    // creature, land and player each count as one pick, regardless of the kinds.
    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Metastatic Evangel proliferates after a response")
                .interaction(&[GROWTH])
                .permanents(
                    P0,
                    &[
                        Permanent::new(EVANGEL).counters(CounterKind::Shield, 1),
                        Permanent::new(Card::Island).counters(CounterKind::Charge, 1),
                    ],
                )
                .hand(P0, &[Prop::ColorlessCreature])
                .permanents(
                    P1,
                    &[
                        Permanent::new(Card::Forest),
                        Permanent::new(Prop::Vanilla).counters(CounterKind::PlusOne, 1),
                    ],
                )
                .hand(P1, &[GROWTH])
                .player_counters(
                    P1,
                    &[
                        Counters {
                            kind: CounterKind::Poison,
                            count: 1,
                        },
                        Counters {
                            kind: CounterKind::Energy,
                            count: 2,
                        },
                    ],
                )
                .actions(&[
                    ME.casts(Prop::ColorlessCreature),
                    Resolve,
                    stack(1),
                    ME.passes(),
                    THEM.casts(GROWTH),
                    THEM.targets(EVANGEL),
                    Resolve,
                    stack(1),
                    Resolve,
                    ME.picks_up_to(EVANGEL),
                    ME.picks_up_to(Card::Island),
                    ME.answers(DecisionKind::ChooseUpTo, Pick::Player { player: P1 }),
                    ME.done_picking(),
                    ME.counters(EVANGEL, CounterKind::Shield, 2),
                    ME.counters(EVANGEL, CounterKind::PlusOne, 2),
                    ME.counters(Card::Island, CounterKind::Charge, 2),
                    THEM.player_counters(CounterKind::Poison, 2),
                    THEM.player_counters(CounterKind::Energy, 3),
                    THEM.counters(Prop::Vanilla, CounterKind::PlusOne, 1),
                    stack(0),
                ]),
        ];
}
