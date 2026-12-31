// Generated from the card store by `just card header`: notes go below the end marker.
//! Runadi, Behemoth Caller {2}{G}
//! Legendary Creature — Cat Shaman, 1/3
//!
//! Whenever you cast a creature spell with mana value 5 or greater, that creature enters with X
//! additional +1/+1 counters on it, where X is its mana value minus 4.
//! Creatures you control with three or more +1/+1 counters on them have haste.
//! {T}: Add {G}.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RunadiBehemothCaller
    .abilities(&[
        Ability::triggered(&Trigger::casts(
            Players::You,
            const { Filter::All(&[creature(), mana_value_at_least(5)]) },
        ))
        .where_x()
        .effect(&enters_with_additional(
            Objects::TriggeredOn,
            CounterKind::PlusOne,
            Amount::Difference(&Amount::ManaValue(Objects::TriggeredOn), &Amount::Fixed(4)),
        )),
        Ability::static_ability(&LayerSpec {
            affected: permanents(
                const {
                    Filter::All(&[
                        creature(),
                        Filter::Whose(&Players::You),
                        with_counters_at_least(CounterKind::PlusOne, 3),
                    ])
                },
            ),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::HASTE)],
        }),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("kurgadon sees the mana value of an endless one cast for x")
                .interaction(&["Kurgadon", "Endless One"])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(
                    P0,
                    &[
                        "Kurgadon", "Wastes", "Wastes", "Wastes", "Wastes", "Wastes", "Wastes",
                    ],
                )
                .hand(P0, &["Endless One"])
                .library(P0, &["Island"; 20])
                .library(P1, &["Island"; 20])
                .actions(&[
                    Action::cast(P0, "Endless One"),
                    Action::answer(P0, DecisionKind::X, Pick::Number { n: 6 }),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::BeginningOfCombat,
                    },
                    Action::assert(Assertion::Life {
                        player: P0,
                        life: 20,
                    }),
                    Action::assert(Assertion::Life {
                        player: P1,
                        life: 20,
                    }),
                    Action::assert(Assertion::Counters {
                        player: P0,
                        card: "Kurgadon",
                        kind: CounterKind::PlusOne,
                        count: 3,
                    }),
                ]),
        ];
}
