// Generated from the card store by `just card header`: notes go below the end marker.
//! Vengeful Townsfolk {2}{W}
//! Creature — Human Citizen, 3/3
//!
//! Whenever one or more other creatures you control die, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread 0ea2d45eb21c, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
)
.batched();

pub static CARD: CardDef = Printed::VengefulTownsfolk
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&add_counters(
        this(),
        CounterKind::PlusOne,
        1,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Vengeful Townsfolk gets no counter for a creature card exiled instead of dying",
    )
    .interaction(&[
        Card::AbandonedSarcophagus,
        Card::AngelOfTheGodPharaoh,
        Card::BabaLysagaNightWitch,
    ])
    .seed(0)
    .at(1, P0, TurnStep::PrecombatMain)
    .battlefield(
        P0,
        &[
            "Vengeful Townsfolk",
            "Baba Lysaga, Night Witch",
            "Angel of the God-Pharaoh",
            "Abandoned Sarcophagus",
        ],
    )
    .library(P0, &["Island"; 20])
    .library(P1, &["Island"; 20])
    .actions(&[
        Action::activate(P0, "Baba Lysaga, Night Witch", 0),
        Action::choose(P0, DecisionKind::ChooseUpTo, "Angel of the God-Pharaoh"),
        Action::answer(P0, DecisionKind::ChooseUpTo, Pick::Done),
        Action::answer(P0, DecisionKind::Attacker, Pick::Done),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::End,
        },
        Action::assert(Assertion::Count {
            player: P0,
            zone: Zone::Exile,
            card: Some("Angel of the God-Pharaoh"),
            count: 1,
        }),
        Action::assert(Assertion::Controls {
            player: P0,
            card: "Vengeful Townsfolk",
            count: 1,
        }),
        Action::assert(Assertion::Pt {
            player: P0,
            card: "Vengeful Townsfolk",
            token: false,
            power: 3,
            toughness: 3,
        }),
    ])];
}
