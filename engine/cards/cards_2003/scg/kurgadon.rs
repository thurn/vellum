// Generated from the card store by `just card header`: notes go below the end marker.
//! Kurgadon {4}{G}
//! Creature — Beast, 3/3
//!
//! Whenever you cast a creature spell with mana value 6 or greater, put three +1/+1 counters on
//! this creature.
// End of the generated card header.
// Provisional (unread b321b675b7ce, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::casts(
    Players::You,
    const { Filter::All(&[Filter::Types(Types::CREATURE), mana_value_at_least(6)]) },
);

pub static CARD: CardDef = Printed::Kurgadon
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&add_counters(
        this(),
        CounterKind::PlusOne,
        3,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("kurgadon sees the mana value of an endless one cast for x")
                .interaction(&["Endless One"])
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
